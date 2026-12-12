// Driver for the Go standard library (crypto/mlkem, crypto/mldsa).
// Implements the contract in ../README.md: info | gen <ALG> <N> | probe <ALG>.
package main

import (
	"bufio"
	"crypto/mldsa"
	"crypto/mlkem"
	"crypto/rand"
	"crypto/x509"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"os"
	"runtime"
	"strconv"
)

var source = "go-stdlib-" + runtime.Version()

var dsaParams = map[string]mldsa.Parameters{
	"ML-DSA-44": mldsa.MLDSA44(), "ML-DSA-65": mldsa.MLDSA65(), "ML-DSA-87": mldsa.MLDSA87(),
}

type rec struct {
	Source string `json:"source"`
	Alg    string `json:"alg"`
	Pk     string `json:"pk,omitempty"`
	Priv   string `json:"priv,omitempty"`
	Msg    string `json:"msg,omitempty"`
	Sig    string `json:"sig,omitempty"`
	ID     string `json:"id,omitempty"`
	Result string `json:"result,omitempty"`
}

type probeCase struct {
	ID, Op, Pk, Msg, Sig, Priv string
}

func die(err error) {
	if err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
}

// export returns the default private-key export: PKCS#8 where crypto/x509
// supports the key type, otherwise the native Bytes() form.
func export(key any, native []byte) []byte {
	if der, err := x509.MarshalPKCS8PrivateKey(key); err == nil {
		return der
	}
	return native
}

func gen(alg string, n int) {
	enc := json.NewEncoder(os.Stdout)
	for i := 0; i < n; i++ {
		r := rec{Source: source, Alg: alg}
		switch alg {
		case "ML-KEM-768":
			dk, err := mlkem.GenerateKey768()
			die(err)
			r.Pk = hex.EncodeToString(dk.EncapsulationKey().Bytes())
			r.Priv = hex.EncodeToString(export(dk, dk.Bytes()))
		case "ML-KEM-1024":
			dk, err := mlkem.GenerateKey1024()
			die(err)
			r.Pk = hex.EncodeToString(dk.EncapsulationKey().Bytes())
			r.Priv = hex.EncodeToString(export(dk, dk.Bytes()))
		default:
			p, ok := dsaParams[alg]
			if !ok {
				die(fmt.Errorf("unsupported alg %s", alg))
			}
			sk, err := mldsa.GenerateKey(p)
			die(err)
			msg := make([]byte, 32)
			rand.Read(msg)
			sig, err := sk.Sign(rand.Reader, msg, &mldsa.Options{})
			die(err)
			r.Pk = hex.EncodeToString(sk.PublicKey().Bytes())
			r.Priv = hex.EncodeToString(export(sk, sk.Bytes()))
			r.Msg = hex.EncodeToString(msg)
			r.Sig = hex.EncodeToString(sig)
		}
		die(enc.Encode(r))
	}
}

func answer(alg string, c probeCase) (res string) {
	defer func() {
		if recover() != nil {
			res = "reject"
		}
	}()
	ok := func(err error) string {
		if err != nil {
			return "reject"
		}
		return "accept"
	}
	pk, _ := hex.DecodeString(c.Pk)
	priv, _ := hex.DecodeString(c.Priv)
	p, isDSA := dsaParams[alg]
	switch c.Op {
	case "import_pub", "encap":
		if isDSA {
			if c.Op == "encap" {
				return "unsupported"
			}
			_, err := mldsa.NewPublicKey(p, pk)
			return ok(err)
		}
		// NewEncapsulationKey performs the FIPS 203 modulus check; Encapsulate cannot fail after it.
		var err error
		if alg == "ML-KEM-768" {
			var ek *mlkem.EncapsulationKey768
			if ek, err = mlkem.NewEncapsulationKey768(pk); err == nil && c.Op == "encap" {
				ek.Encapsulate()
			}
		} else {
			var ek *mlkem.EncapsulationKey1024
			if ek, err = mlkem.NewEncapsulationKey1024(pk); err == nil && c.Op == "encap" {
				ek.Encapsulate()
			}
		}
		return ok(err)
	case "verify":
		if !isDSA {
			return "unsupported"
		}
		msg, _ := hex.DecodeString(c.Msg)
		sig, _ := hex.DecodeString(c.Sig)
		k, err := mldsa.NewPublicKey(p, pk)
		if err != nil {
			return "reject"
		}
		return ok(mldsa.Verify(k, msg, sig, &mldsa.Options{}))
	case "import_priv":
		if len(priv) > 0 && priv[0] == 0x30 {
			_, err := x509.ParsePKCS8PrivateKey(priv)
			return ok(err)
		}
		if isDSA {
			if len(priv) != mldsa.PrivateKeySize {
				return "unsupported" // no expanded-key import
			}
			_, err := mldsa.NewPrivateKey(p, priv)
			return ok(err)
		}
		if len(priv) != mlkem.SeedSize {
			return "unsupported"
		}
		var err error
		if alg == "ML-KEM-768" {
			_, err = mlkem.NewDecapsulationKey768(priv)
		} else {
			_, err = mlkem.NewDecapsulationKey1024(priv)
		}
		return ok(err)
	}
	return "unsupported"
}

func probe(alg string) {
	if _, ok := dsaParams[alg]; !ok && alg != "ML-KEM-768" && alg != "ML-KEM-1024" {
		die(fmt.Errorf("unsupported alg %s", alg))
	}
	sc := bufio.NewScanner(os.Stdin)
	sc.Buffer(make([]byte, 1<<20), 1<<24)
	enc := json.NewEncoder(os.Stdout)
	for sc.Scan() {
		var c probeCase
		if json.Unmarshal(sc.Bytes(), &c) != nil {
			continue
		}
		die(enc.Encode(rec{Source: source, Alg: alg, ID: c.ID, Result: answer(alg, c)}))
	}
}

func main() {
	if len(os.Args) < 2 {
		die(fmt.Errorf("usage: info | gen <ALG> <N> | probe <ALG>"))
	}
	switch os.Args[1] {
	case "info":
		json.NewEncoder(os.Stdout).Encode(map[string]any{"source": source,
			"algs": []string{"ML-KEM-768", "ML-KEM-1024", "ML-DSA-44", "ML-DSA-65", "ML-DSA-87"}})
	case "gen":
		n, err := strconv.Atoi(os.Args[3])
		die(err)
		gen(os.Args[2], n)
	case "probe":
		probe(os.Args[2])
	default:
		die(fmt.Errorf("unknown subcommand %s", os.Args[1]))
	}
}

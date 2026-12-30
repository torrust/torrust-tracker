//! Certificates generated when the test runs, so no key is committed and nothing expires.
use camino::Utf8PathBuf;
use rcgen::{BasicConstraints, CertificateParams, DnType, ExtendedKeyUsagePurpose, IsCa, Issuer, KeyPair, KeyUsagePurpose};
use tempfile::TempDir;

/// A certificate authority and a server certificate it signed, as PEM text.
pub struct Certificates {
    pub ca: String,
    pub server_certificate: String,
    pub server_key: String,
    /// Holds the CA file while the test uses it.
    directory: TempDir,
}

impl Certificates {
    pub fn issue_for(server_name: &str) -> Self {
        let ca_key = KeyPair::generate().expect("generate the CA key");
        let mut ca_params = CertificateParams::new(Vec::<String>::new()).expect("CA parameters");
        ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        ca_params.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::DigitalSignature];
        ca_params.distinguished_name.push(DnType::CommonName, "Torrust test CA");
        let ca = ca_params.self_signed(&ca_key).expect("sign the CA certificate").pem();
        let issuer = Issuer::new(ca_params, ca_key);

        let server_key = KeyPair::generate().expect("generate the server key");
        let mut server_params = CertificateParams::new(vec![server_name.to_string()]).expect("server parameters");
        server_params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
        server_params
            .distinguished_name
            .push(DnType::CommonName, "Torrust test database");
        let server_certificate = server_params
            .signed_by(&server_key, &issuer)
            .expect("sign the server certificate")
            .pem();

        Self {
            ca,
            server_certificate,
            server_key: server_key.serialize_pem(),
            directory: tempfile::tempdir().expect("create a temporary directory"),
        }
    }

    /// Writes the CA certificate to a file and returns its path.
    pub fn ca_file(&self) -> Utf8PathBuf {
        let path = Utf8PathBuf::from_path_buf(self.directory.path().join("ca.pem")).expect("the temporary path is UTF-8");
        std::fs::write(&path, &self.ca).expect("write the CA file");

        path
    }
}

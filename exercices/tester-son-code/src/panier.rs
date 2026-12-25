/// Frais de port : offerts à partir de 5000 centimes.
pub fn frais_de_port(montant: u32) -> u32 {
    if montant >= 5000 { 0 } else { 490 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offre_le_port_a_partir_de_cinquante_euros() {
        // Préparer
        let montant = 5000;
        // Agir
        let frais = frais_de_port(montant);
        // Vérifier
        assert_eq!(frais, 0);
    }

    #[test]
    fn fait_payer_le_port_juste_avant() {
        assert_eq!(frais_de_port(4999), 490);
    }
}

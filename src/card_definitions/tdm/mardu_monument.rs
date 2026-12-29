// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::search(
        SearchSpec::reveal_to_hand(
            SearchFilter::AllOf(&[
                SearchFilter::BasicLand,
                SearchFilter::AnyOf(&[
                    SearchFilter::Subtype("Mountain"),
                    SearchFilter::Subtype("Plains"),
                    SearchFilter::Subtype("Swamp"),
                ]),
            ]),
            1,
        ),
    )])],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(
                    2,
                    &[ChoiceColor::White, ChoiceColor::Black, ChoiceColor::Red],
                ))
            },
            &[Instruction::CreateTokensWithTemporaryKeywords {
                token: Card(5255),
                amount: AmountValue::Fixed(3),
                keywords: Keywords::MENACE.union(Keywords::HASTE),
            }],
        )
    }],
    ..CardRules::EMPTY
};

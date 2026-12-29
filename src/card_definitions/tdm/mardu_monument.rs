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
            ActivationCost::mana_and_tap(ManaCost::with_symbols(
                2,
                &[ChoiceColor::White, ChoiceColor::Black, ChoiceColor::Red],
            ))
            .with_self_sacrifice(),
            &[Instruction::CreateTokensWithTemporaryKeywords {
                token: Card(5255),
                amount: AmountValue::Fixed(3),
                keywords: Keywords::MENACE.union(Keywords::HASTE),
            }],
        )
    }],
    ..CardRules::EMPTY
};

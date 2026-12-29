// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::search(
        SearchSpec::reveal_to_hand(
            SearchFilter::AllOf(&[
                SearchFilter::BasicLand,
                SearchFilter::AnyOf(&[
                    SearchFilter::Subtype("Island"),
                    SearchFilter::Subtype("Mountain"),
                    SearchFilter::Subtype("Plains"),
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
                    1,
                    &[ChoiceColor::White, ChoiceColor::Blue, ChoiceColor::Red],
                ))
            },
            &[Instruction::create_tokens(Card(5237), 2)],
        )
    }],
    ..CardRules::EMPTY
};

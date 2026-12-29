// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::search(
        SearchSpec::reveal_to_hand(
            SearchFilter::AllOf(&[
                SearchFilter::BasicLand,
                SearchFilter::AnyOf(&[
                    SearchFilter::Subtype("Forest"),
                    SearchFilter::Subtype("Island"),
                    SearchFilter::Subtype("Mountain"),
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
                    3,
                    &[ChoiceColor::Blue, ChoiceColor::Red, ChoiceColor::Green],
                ))
            },
            &[Instruction::create_tokens(Card(5303), 1)],
        )
    }],
    ..CardRules::EMPTY
};

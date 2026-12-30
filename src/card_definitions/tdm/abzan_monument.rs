// Directly authored from the pinned complete Oracle/XMage source.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::search(
        SearchSpec::reveal_to_hand(
            SearchFilter::AllOf(&[
                SearchFilter::BasicLand,
                SearchFilter::AnyOf(&[
                    SearchFilter::Subtype("Plains"),
                    SearchFilter::Subtype("Swamp"),
                    SearchFilter::Subtype("Forest"),
                ]),
            ]),
            1,
        ),
    )])],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(
                1,
                &[ChoiceColor::White, ChoiceColor::Black, ChoiceColor::Green],
            ))
            .with_self_sacrifice(),
            &[Instruction::CreateSizedToken {
                token: Card(5326),
                size: AmountValue::GreatestCreatureToughness,
            }],
        )
    }],
    ..CardRules::EMPTY
};

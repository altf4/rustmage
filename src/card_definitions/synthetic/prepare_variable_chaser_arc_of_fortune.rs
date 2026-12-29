// Arc of Fortune prepared face; gated pending validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::OptionalWheel {
            amount: 7,
            shuffle: false,
        }],
    ),
    extras: &CardExtras {
        prepared_identity: Some("@prepare/variable_chaser_arc_of_fortune"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

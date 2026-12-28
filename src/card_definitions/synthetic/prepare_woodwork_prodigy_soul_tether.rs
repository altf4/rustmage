// Soul Tether prepared by Woodwork Prodigy.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::create_tokens(Card(5438), 1)],
    ),
    extras: &CardExtras {
        cost_alternatives: &[ManaCost {
            colored: [0, 0, 0, 0, 1, 0],
            generic: 2,
        }],
        prepared_identity: Some("@prepare/woodwork_prodigy_soul_tether"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

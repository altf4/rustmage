// Seed Suture prepared by Vigorbloom Vanguard; gated pending validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::gain_life(1),
        ],
    ),
    extras: &CardExtras {
        cost_alternatives: &[ManaCost {
            colored: [1, 0, 0, 0, 0, 0],
            generic: 0,
        }],
        prepared_identity: Some("@prepare/vigorbloom_vanguard_seed_suture"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

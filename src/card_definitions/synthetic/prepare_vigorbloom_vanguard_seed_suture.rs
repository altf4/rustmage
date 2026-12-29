// Seed Suture prepared by Vigorbloom Vanguard; gated pending validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::gain_life(1),
        ],
    ),
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(0, &[ChoiceColor::White])],
        prepared_identity: Some("@prepare/vigorbloom_vanguard_seed_suture"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

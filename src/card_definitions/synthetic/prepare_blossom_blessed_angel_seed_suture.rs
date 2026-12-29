// Seed Suture prepared by Blossom-Blessed Angel.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::gain_life(1),
        ],
    ),
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(0, &[ChoiceColor::Green])],
        prepared_identity: Some("@prepare/blossom_blessed_angel_seed_suture"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::NO_POWER_LE_TWO_BLOCKERS,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::OwnTurn,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(generic(5)),
            &[
                Instruction::WaterbendCost(5),
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            ],
        )
    }],
    ..CardRules::EMPTY
};

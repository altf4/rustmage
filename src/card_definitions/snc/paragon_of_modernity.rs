pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(3)),
        &[
            Instruction::IfActivationManaSpent {
                condition: ActivationManaCondition::Colors(ColorCount::Exactly(3)),
                skip: 2,
            },
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::Skip(1),
            Instruction::grow(Subject::Source, 1, 1),
        ],
    )],
    ..CardRules::EMPTY
};

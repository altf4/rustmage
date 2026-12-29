pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 2, 2),
            Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::AttackingCreatures),
            ),
        ],
    ),

    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPOSING_CREATURE),
        &[
            Instruction::DESTROY,
            Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::CreaturesDiedThisTurn),
            ),
        ],
    ),
    ..CardRules::EMPTY
};

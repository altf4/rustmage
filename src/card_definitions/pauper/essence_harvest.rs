pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[
            Instruction::RememberCount(AmountValue::GreatestCreaturePower(CreatureFilter::YOURS)),
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::MovedCount),
            Instruction::GainLife(PlayerSet::Controller, AmountValue::MovedCount),
        ],
    ),
    ..CardRules::EMPTY
};

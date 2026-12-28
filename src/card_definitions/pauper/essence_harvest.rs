pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[
            Instruction::RememberCount(AmountValue::GreatestCreaturePower(CreatureFilter::YOURS)),
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::RememberedCount),
            Instruction::GainLife(PlayerSet::Controller, AmountValue::RememberedCount),
        ],
    ),
    ..CardRules::EMPTY
};

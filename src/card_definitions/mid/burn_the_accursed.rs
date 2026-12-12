pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[
            Instruction::DamageWithController {
                damage: 5,
                controller_damage: 2,
            },
            Instruction::ExileIfDiesThisTurn,
        ],
    ),
    ..CardRules::EMPTY
};

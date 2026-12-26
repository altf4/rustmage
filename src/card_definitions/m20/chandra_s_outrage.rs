pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::DamageTargetAndController {
            damage: 4,
            controller_damage: 2,
        }],
    ),
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::affect_group(
            BattlefieldGroup::OPPOSING_CREATURES,
            BattlefieldGroupEffect::Tap,
        )]),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_CREATURE_COMBAT_DAMAGE_TO_PLAYER,
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};

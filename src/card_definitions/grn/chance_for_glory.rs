pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::GrantForIncarnation(Keywords::INDESTRUCTIBLE),
            ),
            Instruction::ExtraTurnWithEndTrigger(0),
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseGame(PlayerSet::Controller)],
    }],
    ..CardRules::EMPTY
};

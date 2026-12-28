pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GrantCreaturesForIncarnation {
                filter: CreatureFilter::YOURS,
                keywords: Keywords::INDESTRUCTIBLE,
            },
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

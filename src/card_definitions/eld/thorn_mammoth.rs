pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PermanentEntersYou {
            kinds: 1,
            nontoken: false,
            subtype: None,
            include_source: true,
        },
        targets: TargetPlan::up_to(1, TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::FightSource],
    }],
    ..CardRules::EMPTY
};

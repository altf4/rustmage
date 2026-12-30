pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersIfCastByController,
        targets: TargetPlan::up_to(
            2,
            TargetRule::Object(ObjectTarget {
                kinds: CREATURE_KIND,
                max_mana: 2,
                ..ObjectTarget::YOUR_GRAVEYARD
            }),
        ),
        program: &[Instruction::return_targets(ReturnSpec::OWNER)],
    }],
    ..CardRules::EMPTY
};

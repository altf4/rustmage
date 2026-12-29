const REANIMATION_TARGET: TargetRule = TargetRule::Object(ObjectTarget {
    kinds: PERMANENT_KINDS,
    max_mana: 3,
    ..ObjectTarget::YOUR_GRAVEYARD
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::FLASH,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEntersIfCastByController,
            targets: one(REANIMATION_TARGET),
            program: &[Instruction::return_targets(ReturnSpec::OWNER.tapped())],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfBecomesTapped,
            targets: TargetPlan::NONE,
            program: &[Instruction::exile_and_play_this_turn(2)],
        },
    ],
    ..CardRules::EMPTY
};

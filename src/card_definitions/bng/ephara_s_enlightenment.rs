pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEnters,
            &[Instruction::put_counters(
                Subject::Attached,
                CounterKind::PlusOne,
                1,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::enters_you(EntryPredicate::kinds(CREATURE_KIND)),
            &[
                Instruction::may(1),
                Instruction::ReturnSourceToHand(TargetZone::Battlefield),
            ],
        ),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentKeywords(Keywords::FLYING)],
    }],
    ..CardRules::EMPTY
};

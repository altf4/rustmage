pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(3, 0),
            StaticAbilityFragment::AttachmentKeywords(Keywords::VIGILANCE.union(Keywords::TRAMPLE)),
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule::EQUIPPED_CREATURE_DIES),
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::AttachSource],
    }],
    activated: &[ActivatedAbility::equip(generic(3))],
    ..CardRules::EMPTY
};

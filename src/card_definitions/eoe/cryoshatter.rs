const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::attachment_stats(-5, 0)],
}];
const DESTROY: &[Instruction] = &[Instruction::DestroyEventPermanent];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: GROUPS,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::AttachedCreatureBecomesTapped,
            targets: TargetPlan::NONE,
            program: DESTROY,
        },
        TriggeredAbility {
            condition: TriggerCondition::AttachedCreatureDamaged,
            targets: TargetPlan::NONE,
            program: DESTROY,
        },
    ],
    ..CardRules::EMPTY
};

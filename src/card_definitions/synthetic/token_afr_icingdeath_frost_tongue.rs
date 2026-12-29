const BONUS: Stats = Stats {
    power: 2,
    toughness: 0,
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::AttachmentStats(BONUS)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Permanent,
    static_groups: GROUPS,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedAttacks,
        targets: one(TargetRule::DEFENDING_CREATURE),
        program: &[Instruction::Tap(Subject::Targets)],
    }],
    activated: &[ActivatedAbility::equip(generic(2))],
    ..CardRules::EMPTY
};

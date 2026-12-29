// Direct typed behavior from complete pinned Oracle and XMage sources.
const RACCOONS: &[BattlefieldFilter] = &[BattlefieldFilter {
    subtype: Some("Raccoon"),
    ..BattlefieldFilter::YOURS
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Expend(4),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::grow_group(BattlefieldGroup::Matching(RACCOONS), 1, 1),
            Instruction::grant_group(BattlefieldGroup::Matching(RACCOONS), Keywords::VIGILANCE),
        ],
    }],
    ..CardRules::EMPTY
};

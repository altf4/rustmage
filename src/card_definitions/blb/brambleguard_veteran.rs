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
            Instruction::affect_group(
                RACCOONS,
                BattlefieldGroupEffect::Grow {
                    power: 1,
                    toughness: 1,
                    amount: AmountValue::Fixed(1),
                },
            ),
            Instruction::affect_group(RACCOONS, BattlefieldGroupEffect::Grant(Keywords::VIGILANCE)),
        ],
    }],
    ..CardRules::EMPTY
};

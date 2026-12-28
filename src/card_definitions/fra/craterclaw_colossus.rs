// Directly authored from pinned Oracle and XMage sources; admission awaits rules tests.
const ARTIFACTS: CountFilter = CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 16,
    exclude: 0,
    subtype: None,
    basic: false,
    other: false,
    cards_only: false,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::grant_creatures(CreatureSet::YOURS, Keywords::TRAMPLE),
            Instruction::GrowCreaturesScaled {
                filter: CreatureFilter::YOURS,
                excluding_subtype: None,
                amount: AmountValue::Stat(StatValue::Count(ARTIFACTS)),
                power: 1,
                toughness: 0,
            },
        ],
    }],
    ..CardRules::EMPTY
};

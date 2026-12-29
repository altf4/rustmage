// Directly authored from pinned Oracle and XMage sources; admission awaits rules tests.
const ARTIFACTS: CountFilter = CountFilter::controlled(ARTIFACT_KIND);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::affect_group(
            BattlefieldGroup::YOUR_CREATURES,
            BattlefieldGroupEffect::Modify {
                power: 1,
                toughness: 0,
                amount: AmountValue::Stat(StatValue::Count(ARTIFACTS)),
                keywords: Keywords::TRAMPLE,
            },
        )],
    }],
    ..CardRules::EMPTY
};

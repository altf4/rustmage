// The attack trigger is once per declaration, independently of attacker count.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::CreatureGroupBonus {
        filters: &[CreatureFilter::YOURS],
        stats: Stats {
            power: 1,
            toughness: 0,
        },
    }],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YouAttack,
        &[Instruction::Mobilize {
            token: Card(5255),
            amount: AmountValue::Fixed(1),
        }],
    )],
    static_groups: GROUPS,
    ..CardRules::EMPTY
};

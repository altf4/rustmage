// A live granted ability protects current controlled Warrior tokens at own end step.
const GRANT: KeywordGrant = KeywordGrant::matching(
    CreatureFilter {
        subtype: Some("Warrior"),
        tokens: Some(true),
        ..CreatureFilter::YOURS
    },
    Keywords::CANT_BE_SACRIFICED,
)
.when(StatValue::ControllerEndStep);
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::KeywordGrant(GRANT)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::Mobilize {
            token: Card(5255),
            amount: AmountValue::Fixed(2),
        }],
    }],
    activated: &[],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::NONE,
    static_groups: GROUPS,
    ..CardRules::EMPTY
};

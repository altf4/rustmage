// Each controlled Cleric permanent receives the counter.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LifeGained {
            first_only: false,
            own_turn: false,
        },
        targets: TargetPlan::Single(TargetSpec::NONE),
        program: &[Instruction::put_group_counters(
            BattlefieldGroup::Matching(&[BattlefieldFilter {
                subtype: Some("Cleric"),
                ..BattlefieldFilter::YOURS
            }]),
            CounterKind::PlusOne,
            1,
        )],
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
    keywords: Keywords::VIGILANCE.union(Keywords::LIFELINK),
    ..CardRules::EMPTY
};

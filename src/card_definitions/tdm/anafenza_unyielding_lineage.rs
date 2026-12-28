pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureDiesFiltered {
            filter: CreatureFilter {
                tokens: Some(false),
                ..CreatureFilter::OTHER_YOURS
            },
        },
        targets: TargetPlan::Single(TargetSpec::NONE),
        program: &[Instruction::Endure {
            recipient: EndureRecipient::Source,
            amount: AmountValue::Fixed(2),
            token: Card(5326),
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
    keywords: Keywords::FLASH.union(Keywords::FIRST_STRIKE),
    ..CardRules::EMPTY
};

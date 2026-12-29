pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Object(ObjectTarget {
                other: true,
                ..ObjectTarget::YOUR_GRAVEYARD
            }),
            predicate: &TargetPredicate::Subtype("Elf"),
        }),
        program: &[Instruction::RETURN_TO_HAND],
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
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::StaticModifier(StaticModifier {
            own_turn: false,
            requires_life_gain: false,
            filter: CreatureFilter {
                subtype: Some("Elf"),
                ..CreatureFilter::OTHER_YOURS
            },
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        })],
    }],
    ..CardRules::EMPTY
};

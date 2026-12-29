pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Ward,
        targets: TargetPlan::NONE,
        program: &[Instruction::counter_unless_pay(CounterSubject::Related, 1)],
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
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::StaticModifier(StaticModifier {
                own_turn: false,
                requires_life_gain: true,
                filter: CreatureFilter::YOURS,
                stats: Stats {
                    power: 1,
                    toughness: 0,
                },
            }),
            StaticAbilityFragment::KeywordGrant(KeywordGrant {
                condition: None,
                requires_life_gain: true,
                filter: CreatureFilter::YOURS,
                source_only: false,
                own_turn: false,
                keywords: Keywords::TRAMPLE,
            }),
        ],
    }],
    ..CardRules::EMPTY
};

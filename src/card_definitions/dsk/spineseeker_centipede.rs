pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::BasicLand,
            1,
        ))],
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
            StaticAbilityFragment::ScalingModifier(ScalingModifier::source(
                StatValue::AtLeast {
                    value: &StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES,
                    minimum: 4,
                },
                1,
                2,
            )),
            StaticAbilityFragment::KeywordGrant(KeywordGrant::source(Keywords::VIGILANCE).when(
                StatValue::AtLeast {
                    value: &StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES,
                    minimum: 4,
                },
            )),
        ],
    }],
    ..CardRules::EMPTY
};

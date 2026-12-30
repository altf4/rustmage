const ATTACKERS: CreatureFilter = CreatureFilter {
    attacking: true,
    ..CreatureFilter::YOURS
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                ATTACKERS,
                Keywords::TRAMPLE,
            )),
            StaticAbilityFragment::CreatureGroupBonus {
                filters: &[ATTACKERS],
                stats: Stats {
                    power: 1,
                    toughness: 0,
                },
            },
        ],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::AnyPlayerCastAtLeastTwoSpellsLastTurn,
            event: &TriggerCondition::EACH_UPKEEP,
        },
        &[Instruction::TransformSource],
    )],
    ..CardRules::EMPTY
};

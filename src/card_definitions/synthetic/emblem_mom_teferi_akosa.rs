pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    deck_limit: None,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::CreatureGroupBonus {
                filters: &[CreatureFilter {
                    relation: 0,
                    other: false,
                    subtype: Some("Knight"),
                    keyword: Keywords::NONE,
                    attacking: false,
                    tokens: None,
                    artifact: false,
                }],
                stats: Stats {
                    power: 1,
                    toughness: 0,
                },
            },
            StaticAbilityFragment::ControlledPermanentWard {
                filter: ControlledPermanentFilter {
                    subtype: Some("Knight"),
                    ..ControlledPermanentFilter::ANY
                },
                other: false,
                ability: 0,
            },
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::Ward),
        targets: TargetPlan::NONE,
        program: &[Instruction::CounterUnlessPay {
            cost: generic(1),
            subject: CounterSubject::Related,
            exile: false,
            unpaid_skip: 0,
        }],
    }],
    ..CardRules::EMPTY
};

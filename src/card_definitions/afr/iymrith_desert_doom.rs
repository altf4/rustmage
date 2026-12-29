pub(in crate::cards) const RULES: CardRules = CardRules {
    keywords: Keywords::FLYING,
    effect: Effect::Creature(5, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::SourceConditionalWard {
            condition: StatValue::SourceUntapped,
            ability: 0,
        }],
    }],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::Ward),
            targets: TargetPlan::NONE,
            program: &[Instruction::counter_unless_pay(CounterSubject::Related, 4)],
        },
        TriggeredAbility {
            condition: TriggerCondition::PlayerDamaged {
                subject: DamageSubject::Source,
                combat_only: true,
                opponent_only: false,
                one_or_more: false,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::draw(1),
                Instruction::DrawToHandSize {
                    players: PlayerSet::Controller,
                    size: 3,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};

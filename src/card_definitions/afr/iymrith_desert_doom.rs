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
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::Ward),
            &[Instruction::counter_unless_pay::<4>(
                CounterSubject::Related,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            &[
                Instruction::draw(1),
                Instruction::DrawToHandSize {
                    players: PlayerSet::Controller,
                    size: 3,
                },
            ],
        ),
    ],
    ..CardRules::EMPTY
};

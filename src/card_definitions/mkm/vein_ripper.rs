pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Ward,
            &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::Sacrifice,
                    players: PlayerSet::Opponent,
                    filter: SacrificeFilter::CREATURE,
                    amount: AmountValue::Fixed(1),
                    optional_skip: Some(1),
                },
                Instruction::Skip(1),
                Instruction::CounterRelated,
            ],
        ),
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule::CREATURE_DIES),
            targets: one(TargetRule::OPPONENT),
            program: &[
                Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(2)),
                Instruction::gain_life(2),
            ],
        },
    ],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};

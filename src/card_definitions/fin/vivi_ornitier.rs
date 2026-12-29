pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::OwnTurn,
        once_per_turn: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::ZERO,
            &[Instruction::AddMana(ManaProduction::SourcePowerSplit {
                first: ChoiceColor::Blue,
                second: ChoiceColor::Red,
            })],
        )
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Noncreature,
            ordinal: None,
        },
        &[
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::damage_players(PlayerSet::Opponent, 1),
        ],
    )],
    ..CardRules::EMPTY
};

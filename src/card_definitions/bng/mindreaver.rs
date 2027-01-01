pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Targeted {
                filter: &CastFilter::Any,
                target: CastTarget::Source,
            },
            ordinal: None,
        },
        targets: one(TargetRule::Player {
            opponent_only: false,
        }),
        program: &[Instruction::ExileTopLibrary {
            players: PlayerSet::Targeted,
            amount: AmountValue::Fixed(3),
            result: LibraryExile::Link,
        }],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Blue; 2]))
        },
        one(TargetRule::SpellNamedByLinkedExile),
        &[Instruction::Counter],
    )],
    ..CardRules::EMPTY
};

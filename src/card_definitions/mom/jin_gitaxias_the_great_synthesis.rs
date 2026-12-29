pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility::ward::<2>(),
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::ManaValueMinimum {
                    filter: &CastFilter::Noncreature,
                    minimum: 3,
                },
                ordinal: None,
            },
            &[Instruction::draw(1)],
        ),
    ],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(StatValue::ControllerHandSize, 7),
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Blue])),
            &[Instruction::ExileBattlefieldSourceReturn {
                transformed: true,
                under_owner: true,
            }],
        )
    }],
    ..CardRules::EMPTY
};

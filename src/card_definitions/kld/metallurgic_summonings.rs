pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorcery,
            ordinal: None,
        },
        &[Instruction::CreateSizedToken {
            token: Card::from_catalogue_id(17851),
            size: AmountValue::CastSpellManaValue,
        }],
    )],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(
            StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)),
            6,
        ),
        ..ActivatedAbility::untargeted(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Blue; 2]))
            },
            &[Instruction::ReturnOwnGraveyardKindsToHand(
                INSTANT_OR_SORCERY,
            )],
        )
    }],
    ..CardRules::EMPTY
};

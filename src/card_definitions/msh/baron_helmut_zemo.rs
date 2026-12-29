// Direct typed behavior from the full frozen Oracle and pinned Java.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CastFromHand(&TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Colors {
                filter: &CastFilter::Any,
                mask: colors::BLACK,
            },
            ordinal: None,
        }),
        &[Instruction::connive(Subject::Source, 1)],
    )],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::SourceAttackedThisTurn,
        once_per_turn: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ExileGraveyardSymbols {
                        color: ChoiceColor::Black,
                        minimum: 15,
                    },
                    filter: SacrificeFilter::ANY,
                }),
                ..ActivationCost::ZERO
            },
            &[Instruction::CopyPaidExiledCardsFree { maximum_casts: 3 }],
        )
    }],
    ..CardRules::EMPTY
};

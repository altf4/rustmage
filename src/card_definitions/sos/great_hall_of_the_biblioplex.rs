// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost {
                life: 1,
                ..ActivationCost::TAP
            },
            &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::any_color(1),
                quality: &ManaQuality::restricted(ManaRestriction::InstantSorcery),
            })],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(5)),
            &[Instruction::AnimateSourceIfNoncreature {
                spec: AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Named(&["Wizard"]),
                    base: Some((2, 4)),
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::Permanent,
                },
                ability: 0,
            }],
        ),
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorcery,
            ordinal: None,
        }),
        &[Instruction::grow(Subject::Source, 1, 0)],
    )],
    ..CardRules::EMPTY
};

// Graveyard exile is a paid nontarget cost; both animation routes expire at cleanup.
const FORM: AnimationSpec = AnimationSpec {
    artifact: true,
    creature_types: AnimationCreatureTypes::Unchanged,
    base: None,
    keywords: Keywords::NONE,
    duration: AnimationDuration::EndOfTurn,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::VIGILANCE.union(Keywords::TRAMPLE),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ExileGraveyard,
                    filter: SacrificeFilter::ARTIFACT_OR_CREATURE,
                }),
                ..ActivationCost::ZERO
            },
            &[Instruction::animate(Subject::Source, &FORM)],
        ),
        ActivatedAbility::crew::<3>(),
    ],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 7,
            toughness: 6,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

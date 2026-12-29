const ACTIVATION: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::LookAtLibraryTop],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CastFromLibraryTop(
                CastFilter::AnyOf(&[CastFilter::Artifact, CastFilter::Colorless]),
            )],
        },
    ],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            life: 1,
            ..ActivationCost::TAP
        },
        program: &[Instruction::ExileTopLibrary {
            players: PlayerSet::Controller,
            amount: AmountValue::Fixed(1),
            result: LibraryExile::Only,
        }],
        ..ACTIVATION
    }],
    ..CardRules::EMPTY
};

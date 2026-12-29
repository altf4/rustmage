// Direct typed behavior from the pinned Oracle and XMage sources.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    keywords: Keywords::VIGILANCE,
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::LookAtLibraryTop],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CastFromLibraryTop(
                CastFilter::Subtype("Ally"),
            )],
        },
    ],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::ZERO.with_self_sacrifice(),
        &[Instruction::affect_group(
            BattlefieldGroup::YOUR_CREATURES,
            BattlefieldGroupEffect::Modify {
                power: 0,
                toughness: 5,
                amount: AmountValue::Fixed(1),
                keywords: Keywords::INDESTRUCTIBLE,
            },
        )],
    )],
    ..CardRules::EMPTY
};

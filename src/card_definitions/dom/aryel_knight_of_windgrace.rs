// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::VIGILANCE,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(2, &[ChoiceColor::White])),
            &[Instruction::create_tokens(Card::from_catalogue_id(5259), 1)],
        ),
        ActivatedAbility::battlefield(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::TapXPermanents,
                    filter: SacrificeFilter {
                        other: true,
                        subtype: Some("Knight"),
                        ..SacrificeFilter::ANY
                    },
                }),
                ..ActivationCost::mana_and_tap(ManaCost::BLACK)
            },
            one(TargetRule::PowerAtMostX {
                base: &TargetRule::CREATURE,
                x: None,
            }),
            &[Instruction::DESTROY],
        ),
    ],
    ..CardRules::EMPTY
};

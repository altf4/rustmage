// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::SacrificePermanents(2),
                    filter: SacrificeFilter {
                        kinds: ENCHANTMENT_KIND,
                        ..SacrificeFilter::ANY
                    },
                }),
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::White]))
            },
            &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
        )
    }],
    ..CardRules::EMPTY
};

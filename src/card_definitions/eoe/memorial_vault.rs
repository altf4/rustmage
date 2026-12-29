// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                kinds: ARTIFACT_KIND,
                ..SacrificeFilter::OTHER_CREATURE
            })),
            ..ActivationCost::TAP
        },
        &[Instruction::ExileTopPlay {
            player: PlayerSet::Controller,
            amount: AmountValue::SacrificeCostManaValueWithBonus(1),
            next_turn: false,
        }],
    )],
    ..CardRules::EMPTY
};

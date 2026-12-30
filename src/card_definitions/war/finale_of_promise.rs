// Direct typed behavior from the pinned Oracle and XMage sources.
const fn graveyard_role(base: &'static TargetRule) -> TargetSpec {
    TargetSpec::up_to(
        1,
        TargetRule::ManaValueAtMost {
            base,
            amount: AmountValue::ChosenX,
            maximum: None,
        },
    )
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            graveyard_role(&TargetRule::in_your_graveyard(INSTANT_KIND)),
            graveyard_role(&TargetRule::in_your_graveyard(SORCERY_KIND)),
        ]),
        &[
            Instruction::CastTargetedGraveyardFreeRemembering,
            Instruction::CopyRememberedResolutionSpells {
                minimum_x: 10,
                copies: 2,
            },
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

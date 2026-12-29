// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::tap(&[
        Instruction::AddMana(ManaProduction::Choice {
            mask: colors::BLUE | colors::GREEN,
            amount: 1,
        }),
        Instruction::GainLifeIfControlsAny {
            filters: &[ControlledPermanentFilter {
                all_kinds: PLANESWALKER_KIND,
                legendary: false,
                subtype: Some("Nissa"),
            }],
            amount: 2,
        },
    ])],
    ..CardRules::EMPTY
};

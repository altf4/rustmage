// Direct typed Oracle/XMage behavior; full printed obligations pinned in paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::create_tokens(Card::SosSpiritToken, 1)],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::ZERO),
        flashback_additional: Some(AdditionalCost {
            kind: EffectChoiceKind::TapPermanents(3),
            filter: SacrificeFilter::OTHER_CREATURE,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

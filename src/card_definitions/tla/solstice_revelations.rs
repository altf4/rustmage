// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ExileUntilNonlandCastBelowOrHand(
            AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Mountain"),
                ..CountFilter::controlled(LAND_KIND)
            })),
        )],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(6, &[ChoiceColor::Red])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

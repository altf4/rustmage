// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5247),
        1,
    )])],
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::Behold,
            filter: SacrificeFilter {
                other: true,
                subtype: Some("Merfolk"),
                ..SacrificeFilter::ANY
            },
        }),
        cost_alternatives: &[ManaCost::with_symbols(3, &[ChoiceColor::Blue])],
        mana_alternative_replaces_additional: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

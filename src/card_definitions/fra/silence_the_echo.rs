// Direct Oracle behavior; admission awaits additional-cost rules validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[Instruction::DESTROY],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::sacrifice(SacrificeFilter {
            kinds: CREATURE_KIND | PLANESWALKER_KIND,
            ..SacrificeFilter::ANY
        })),
        cost_alternatives: &[ManaCost::with_symbols(4, &[ChoiceColor::Black])],
        mana_alternative_replaces_additional: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

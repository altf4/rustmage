const SHRINES: AmountValue = AmountValue::Stat(StatValue::Count(CountFilter {
    subtype: Some("Shrine"),
    ..CountFilter::controlled(0)
}));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::FilteredCost {
                    action: CostAction::Discard,
                    any: &[CostMatch::Kinds(LAND_KIND), CostMatch::Subtype("Shrine")],
                },
                filter: SacrificeFilter::ANY,
            }),
            ..ActivationCost::mana(generic(1))
        },
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[Instruction::damage_amount(SHRINES)],
    )],
    ..CardRules::EMPTY
};

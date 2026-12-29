const SHRINES: AmountValue = AmountValue::Stat(StatValue::Count(CountFilter {
    subtype: Some("Shrine"),
    ..CountFilter::controlled(0)
}));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::FilteredCost {
                    action: CostAction::Discard,
                    any: &[CostMatch::Kinds(LAND_KIND), CostMatch::Subtype("Shrine")],
                },
                filter: SacrificeFilter::ANY,
            }),
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::CREATURE_OR_PLANESWALKER),
        program: &[Instruction::Damage(SHRINES)],
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::affect_group(
            BattlefieldGroup::CREATURES,
            BattlefieldGroupEffect::RemoveKeywords(Keywords::FLYING),
        )],
    ),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::SacrificeSnowLand,
                filter: SacrificeFilter::LAND,
            }),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
        once_per_turn: false,
        sorcery: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            tap: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ExileGraveyard,
                filter: SacrificeFilter::CREATURE,
            }),
            ..ActivationCost::ZERO
        },
        origin: ActivationOrigin::Battlefield,
        sorcery: true,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
        guard: ActivationGuard::Always,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateCopyOfExileCost {
            exceptions: CopyExceptions {
                base: Some((0, 0)),
                artifact: true,
                add_construct_subtype: true,
                construct_bonuses: 1,
                ..CopyExceptions::NONE
            },
            temporary_keywords: Keywords::HASTE,
        }],
    }],
    ..CardRules::EMPTY
};

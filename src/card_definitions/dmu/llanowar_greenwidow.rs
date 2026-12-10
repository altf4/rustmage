const DOMAIN: CardExtras = CardExtras {
    activation_generic_reductions: &[(
        0,
        ActivationGenericReduction::Stat {
            value: StatValue::ControllerDomain,
            multiplier: 1,
        },
    )],
    ..CardExtras::EMPTY
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::REACH.union(Keywords::TRAMPLE),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            colored: [0, 0, 0, 0, 1, 0],
            generic: 7,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::CaptureEntryResult,
            Instruction::ReturnSourceToBattlefield { tapped: true },
            Instruction::GrantEntryResultPermanentAbility(
                rustmage_core::engine::SelfGrantedAbilityKind::ExileOnLeavingBattlefield,
            ),
        ],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Graveyard,
        exhaust: false,
        cycling: false,
        sorcery: false,
        once_per_turn: false,
    }],
    extras: &DOMAIN,
    ..CardRules::EMPTY
};

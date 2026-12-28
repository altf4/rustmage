// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::SearchLibraryAndOrGraveyardToHand(
            SearchFilter::Name("Ajani, Valiant Protector"),
        )],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::RememberAnyPermanents,
                players: PlayerSet::Controller,
                filter: SacrificeFilter::CREATURE,
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            },
            Instruction::PreventCombatDamageFromRememberedPermanents,
        ],
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
    }],
    ..CardRules::EMPTY
};

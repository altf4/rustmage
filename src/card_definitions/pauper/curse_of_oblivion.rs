pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::PLAYER)),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::EnchantedPlayerTurn,
            event: &TriggerCondition::EACH_UPKEEP,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::ExileGraveyard,
            players: PlayerSet::Active,
            filter: SacrificeFilter::ANY,
            amount: AmountValue::Fixed(2),
            optional_skip: None,
        }],
    }],
    extras: &CardExtras {
        enchant_player: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Shield, 2)],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayRemoveCounterFromControlledPermanent {
                bearer_kinds: 1 | 64,
                skip: 2,
            },
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(7240),
                amount: 1,
                tapped: false,
            },
        ],
    }],
    ..CardRules::EMPTY
};

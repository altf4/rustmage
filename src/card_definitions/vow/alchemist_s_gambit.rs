pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExtraTurnWithoutDamagePrevention {
                end_trigger: Some(0),
            },
            Instruction::ExileResolvingSpell,
        ],
    ),
    extras: &CardExtras {
        cleave: Some(&CleaveSpec {
            mana: ManaCost::with_symbols(
                4,
                &[ChoiceColor::Blue, ChoiceColor::Blue, ChoiceColor::Red],
            ),
            x_symbols: 0,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ExtraTurnWithoutDamagePrevention { end_trigger: None },
                Instruction::ExileResolvingSpell,
            ],
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::LoseGame(PlayerSet::Controller)],
    )],
    ..CardRules::EMPTY
};

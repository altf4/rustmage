// Complete pinned Oracle and XMage back face.
const fn loyalty(n: i32) -> ActivationCost {
    ActivationCost {
        colored: [0; 6],
        generic: 0,
        alternatives: &[],
        additional: None,
        mana_component: false,
        tap: false,
        sacrifice: false,
        exile_self: false,
        discard: false,
        life: 0,
        remove: None,
        loyalty: Some(n),
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_FIRST_MAIN,
        &[
            Instruction::may_pay(
                &[ResolutionCost::mana(ManaCost::with_symbols(
                    0,
                    &[ChoiceColor::Blue],
                ))],
                1,
            ),
            Instruction::TransformSource,
        ],
    )],
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                loyalty(-1),
                &[
                    Instruction::mill(PlayerSet::Controller, 3),
                    Instruction::may_recover_milled(MilledFilter::Permanent),
                ],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                loyalty(-3),
                &[Instruction::create_tokens(Card(5474), 2)],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                loyalty(-6),
                &[Instruction::CreateEmblemForChosenCreatureType(Card(5475))],
            )
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const CAST_CHAPTER: &[Instruction] = &[
    Instruction::RememberSourceLinkedExiles,
    Instruction::GrantExiled(ExileGrant {
        payment: ExilePayment::AnyColor,
        ..ExileGrant::cast(ExileWindow::ThisTurn)
    }),
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[
                Instruction::mill(PlayerSet::Each, 4),
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::ExileOnePerGraveyardLinked {
                        kinds: CREATURE_KIND | PLANESWALKER_KIND,
                    },
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter::ANY,
                    amount: AmountValue::Fixed(0),
                    optional_skip: None,
                },
            ],
        ),
        TriggeredAbility::untargeted(TriggerCondition::Chapter { number: 2 }, CAST_CHAPTER),
        TriggeredAbility::untargeted(TriggerCondition::Chapter { number: 3 }, CAST_CHAPTER),
    ],
    ..CardRules::EMPTY
};

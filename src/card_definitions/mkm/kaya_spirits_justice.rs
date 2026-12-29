// Complete Oracle and pinned XMage implementation.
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
const OPPONENT_CREATURE: TargetRule = TargetRule::OPPOSING_CREATURE;
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledCreaturesOrGraveyardCardsExiled,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::your_permanent(0),
            predicate: &TargetPredicate::Token,
        }),
        program: &[Instruction::CopyChosenExiledTriggerCreature],
    }],
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                loyalty(2),
                &[
                    Instruction::surveil(2),
                    Instruction::ChooseObjects {
                        kind: EffectChoiceKind::ExileCardFromAnyGraveyard,
                        players: PlayerSet::Controller,
                        filter: SacrificeFilter::ANY,
                        amount: AmountValue::Fixed(1),
                        optional_skip: None,
                    },
                ],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(loyalty(1), &[Instruction::create_tokens(Card(5477), 1)])
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                loyalty(-2),
                TargetPlan::Groups(&[
                    TargetSpec::one(TargetRule::YOUR_CREATURE),
                    TargetSpec::up_to(1, OPPONENT_CREATURE),
                ]),
                &[Instruction::all_targets(TargetMove::Exile)],
            )
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

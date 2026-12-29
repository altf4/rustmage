pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::GraveyardTargetForHand,
                players: PlayerSet::Opponent,
                filter: SacrificeFilter::CREATURE,
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            },
            Instruction::CaptureEntryResult,
            Instruction::ReturnOtherGraveyardTargetsToBattlefield,
            Instruction::GrantEntryResultKeywords {
                keywords: Keywords::HASTE,
                permanent: true,
            },
            Instruction::ScheduleEntryResultExile {
                own_end_step: false,
            },
        ],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost {
            generic: 4,
            colored: [0, 0, 1, 1, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

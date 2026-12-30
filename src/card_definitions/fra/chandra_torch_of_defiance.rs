// Authored from the complete pinned Oracle and XMage implementations.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[
                Instruction::ExileTopMayCastPaid,
                Instruction::IfOfferedCastCommitted { skip: 1 },
                Instruction::damage_players(PlayerSet::Opponent, 2),
            ],
        ),
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::AddMana(ManaProduction::colored(
                ChoiceColor::Red,
                2,
            ))],
        ),
        ActivatedAbility::loyalty(-3, one(TargetRule::CREATURE), &[Instruction::damage(4)]),
        ActivatedAbility::loyalty(
            -7,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card(5465))],
        ),
    ],
    ..CardRules::EMPTY
};

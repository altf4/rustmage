// Authored from the complete pinned Oracle and XMage implementations.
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
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                loyalty(1),
                &[
                    Instruction::ExileTopMayCastPaid,
                    Instruction::IfOfferedCastCommitted { skip: 1 },
                    Instruction::damage_players(PlayerSet::Opponent, 2),
                ],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                loyalty(1),
                &[Instruction::AddMana(ManaProduction::colored(
                    ChoiceColor::Red,
                    2,
                ))],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                loyalty(-3),
                one(TargetRule::CREATURE),
                &[Instruction::damage(4)],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(loyalty(-7), &[Instruction::CreateEmblem(Card(5465))])
        },
    ],
    ..CardRules::EMPTY
};

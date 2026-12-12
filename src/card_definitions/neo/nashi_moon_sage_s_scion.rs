pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    activated: &[ActivatedAbility::ninjutsu(ManaCost {
        generic: 3,
        colored: [0, 0, 1, 0, 0, 0],
    })],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Source,
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileTopLibraryRemember {
                players: PlayerSet::Each,
                amount: AmountValue::Fixed(1),
            },
            Instruction::GrantLimitedExilePlays {
                limit: 1,
                next_turn: false,
                life_instead_of_mana: true,
            },
        ],
    }],
    ..CardRules::EMPTY
};

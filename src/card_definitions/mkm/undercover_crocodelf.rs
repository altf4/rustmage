pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card::from_catalogue_id(5296), 1)],
    }],
    extras: &CardExtras {
        disguise: Some(DisguiseSpec {
            mana: ManaCost {
                colored: [0, 0, 0, 0, 2, 0],
                generic: 3,
            },
            alternatives: &[
                ManaCost {
                    colored: [0, 1, 0, 0, 1, 0],
                    generic: 3,
                },
                ManaCost {
                    colored: [0, 2, 0, 0, 0, 0],
                    generic: 3,
                },
            ],
            modifier: DisguiseCostModifier::None,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

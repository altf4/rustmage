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
                Instruction::gain_life(2),
                Instruction::AddMana(ManaProduction::Tagged {
                    production: &ManaProduction::Choice {
                        mask: colors::WHITE | colors::BLUE | colors::RED,
                        amount: 1,
                    },
                    quality: &ManaQuality::restricted(ManaRestriction::NoncreatureSpell),
                }),
            ],
        ),
        ActivatedAbility::loyalty(
            -2,
            TargetPlan::NONE,
            &[
                Instruction::draw(1),
                Instruction::may(1),
                Instruction::DiscardOneReflexiveNonlandManaValue(0),
            ],
        ),
        ActivatedAbility::loyalty(
            -6,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card::from_catalogue_id(10090))],
        ),
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: one(TargetRule::CREATURE_OR_PLANESWALKER),
        program: &[Instruction::damage_amount(
            AmountValue::DiscardedCardManaValue,
        )],
    }],
    ..CardRules::EMPTY
};

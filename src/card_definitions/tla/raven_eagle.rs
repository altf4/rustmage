// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEntersOrAttacks,
            targets: TargetPlan::up_to(1, TargetRule::graveyard(0, TargetRelation::Any)),
            program: &[
                Instruction::exile_counted(CREATURE_KIND),
                Instruction::if_any_counted(1),
                Instruction::create_tokens(Card(5296), 1),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::CardDrawn {
                relation: CastRelation::You,
                ordinal: Some(2),
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(1)),
                Instruction::gain_life(1),
            ],
        },
    ],
    ..CardRules::EMPTY
};

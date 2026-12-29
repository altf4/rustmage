// Oracle and official Star Trek release notes; no pinned XMage class exists.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::Object(ObjectTarget {
                kinds: CREATURE_KIND,
                max_mana: 3,
                ..ObjectTarget::YOUR_GRAVEYARD
            })),
            program: &[
                Instruction::ExileGraveyardTargetCopyWithNextEndStepSacrifice {
                    keywords: Keywords::HASTE,
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::CardsLeaveGraveyard(0),
            targets: TargetPlan::NONE,
            program: &[Instruction::LoseOpponentGainSame(AmountValue::Fixed(1))],
        },
    ],
    ..CardRules::EMPTY
};

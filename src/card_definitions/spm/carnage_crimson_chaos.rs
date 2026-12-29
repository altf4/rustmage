// Complete typed Oracle obligations; the exact returned creature owns both acquired abilities.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::Object(ObjectTarget {
                kinds: CREATURE_KIND,
                max_mana: 3,
                ..ObjectTarget::YOUR_GRAVEYARD
            })),
            program: &[Instruction::ReturnToBattlefieldWithAttackTrigger(1)],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::COMBAT_DAMAGE_TO_PLAYER),
            &[Instruction::SacrificeSource],
        ),
    ],
    extras: &CardExtras {
        mayhem_cost: Some(ManaCost::with_symbols(
            0,
            &[ChoiceColor::Black, ChoiceColor::Red],
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

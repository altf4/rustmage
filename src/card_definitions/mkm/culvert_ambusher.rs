pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrTurnsFaceUp,
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::RequireSubjectCombat {
            subject: Subject::Targets,
            requirement: CombatRequirement::Block,
            duration: CombatRequirementDuration::ThisTurn,
        }],
    }],
    extras: &CardExtras {
        disguise: Some(DisguiseSpec::fixed(ManaCost::with_symbols(
            4,
            &[ChoiceColor::Green],
        ))),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

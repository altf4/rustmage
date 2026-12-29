// Direct typed behavior from complete pinned Oracle/XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::SourceSneakedThisTurn,
            event: &TriggerCondition::SelfEnters,
        },
        &[Instruction::grow_group(
            BattlefieldGroup::YOUR_CREATURES,
            2,
            0,
        )],
    )],
    extras: &CardExtras {
        sneak_costs: &[ManaCost::with_symbols(3, &[ChoiceColor::White; 2])],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White])),
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::FIRST_STRIKE,
        }],
    )],
    ..CardRules::EMPTY
};

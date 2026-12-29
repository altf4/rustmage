pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::HASTE,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(1))
        },
        &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Fixed([0, 1, 1, 1, 0, 0]),
            quality: &ManaQuality::restricted(ManaRestriction::InstantSorcery),
        })],
    )],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::up_to(1, TargetRule::in_your_graveyard(INSTANT_OR_SORCERY)),
        program: &[Instruction::RETURN_TO_HAND],
    }],
    ..CardRules::EMPTY
};

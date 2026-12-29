pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::graveyard(0, TargetRelation::Any)),
        program: &[Instruction::EXILE],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            exile_self: true,
            ..ActivationCost::mana(generic(1))
        },
        &[
            Instruction::ExileGraveyard(PlayerSet::Each),
            Instruction::draw(1),
        ],
    )],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::up_to(1, TargetRule::graveyard(0, TargetRelation::Any)),
        program: &[Instruction::EXILE],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(2)),
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::FLYING,
        }],
    )],
    ..CardRules::EMPTY
};

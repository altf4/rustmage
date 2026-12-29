pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OncePerTurn(&TriggerCondition::LifeGained {
            first_only: false,
            own_turn: false,
        }),
        &[Instruction::draw(1)],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(
            4,
            &[ChoiceColor::White, ChoiceColor::Green],
        )),
        one(TargetRule::CREATURE),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::LIFELINK.union(Keywords::TRAMPLE),
        }],
    )],
    ..CardRules::EMPTY
};

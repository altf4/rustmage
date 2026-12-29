pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::Keyword(Keywords::FLYING),
        }),
        program: &[Instruction::damage(3)],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        cycling: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                alternatives: &[ManaCost::with_symbols(0, &[ChoiceColor::Green])],
                discard: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red]))
            },
            &[Instruction::draw(1)],
        )
    }],
    ..CardRules::EMPTY
};

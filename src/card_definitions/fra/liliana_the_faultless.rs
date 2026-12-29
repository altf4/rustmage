// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::other_enters_you(EntryPredicate::kinds(
            CREATURE_KIND | PLANESWALKER_KIND,
        )),
        &[Instruction::gain_life(1)],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            tap: true,
            ..ActivationCost::mana(generic(1))
        },
        one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND | PLANESWALKER_KIND,
            other: true,
            ..ObjectTarget::YOURS
        })),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::HEXPROOF,
        }],
    )],
    ..CardRules::EMPTY
};

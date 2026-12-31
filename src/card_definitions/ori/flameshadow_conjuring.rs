// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Enters {
                relation: CastRelation::You,
                other: false,
                predicate: EntryPredicate::nontoken(CREATURE_KIND),
            },
            &[
                Instruction::may_pay(&[ResolutionCost::mana(ManaCost::RED)], 1),
                Instruction::CreateHastyEnteringCreatureCopyNextEndExile { ability: 1 },
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::DelayedTargetEvent,
            &[Instruction::ExileDelayedBattlefieldObjects],
        ),
    ],
    ..CardRules::EMPTY
};

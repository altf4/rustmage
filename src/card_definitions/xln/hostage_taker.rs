// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND | ARTIFACT_KIND,
            other: true,
            ..ObjectTarget::ANY
        })),
        program: &[
            Instruction::ExileUntilSourceLeaves(ExileFollowUp::RememberResult),
            Instruction::GrantExiled(ExileGrant {
                payment: ExilePayment::AnyType,
                ..ExileGrant::cast(ExileWindow::WhileExiled)
            }),
        ],
    }],
    ..CardRules::EMPTY
};

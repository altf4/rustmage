// Direct typed behavior; complete Oracle body and pinned XMage sources reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::FLASH.union(Keywords::FLYING),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(1, TargetRule::OTHER_CREATURE),
        program: &[Instruction::ChangeTargetCreatureForm(AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::All,
            base: Some((4, 4)),
            keywords: Keywords::NONE,
            duration: AnimationDuration::EndOfTurn,
        })],
    }],
    ..CardRules::EMPTY
};

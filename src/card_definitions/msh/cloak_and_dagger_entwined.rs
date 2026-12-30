// Direct full Oracle behavior, including independent partial target legality.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::LIFELINK.union(Keywords::DEATHTOUCH),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::OPPONENT),
            TargetSpec::up_to(
                1,
                TargetRule::Grouped {
                    base: &TargetRule::CREATURE,
                    constraint: TargetGroupConstraint::ControllerOfPlayerGroup(0),
                },
            ),
        ]),
        program: &[Instruction::RevealTargetHandExileUntilSourceLeaves],
    }],
    ..CardRules::EMPTY
};

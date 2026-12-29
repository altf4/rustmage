// Direct typed behavior from complete Oracle and pinned XMage sources.
const CONTROLLED: TargetRule = TargetRule::your_permanent(0);
const COST: ActivationCost = ActivationCost {
    tap: true,
    ..ActivationCost::mana(generic(2))
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::draw(1)])],
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                COST,
                one(TargetRule::Filtered {
                    base: &CONTROLLED,
                    predicate: &TargetPredicate::Subtype("Mount"),
                }),
                &[Instruction::MarkSaddled(Subject::Targets)],
            )
        },
        ActivatedAbility::battlefield(
            COST,
            one(TargetRule::Filtered {
                base: &CONTROLLED,
                predicate: &TargetPredicate::Subtype("Vehicle"),
            }),
            &[Instruction::animate(
                Subject::Targets,
                &AnimationSpec {
                    artifact: true,
                    creature_types: AnimationCreatureTypes::Unchanged,
                    base: None,
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::EndOfTurn,
                },
            )],
        ),
    ],
    ..CardRules::EMPTY
};

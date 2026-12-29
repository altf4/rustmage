// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::CANT_BE_BLOCKED,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal {
            modes: &[
                SpellMode {
                    text: "Put two +1/+1 counters on this creature.",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::put_counters(
                        Subject::Source,
                        CounterKind::PlusOne,
                        2,
                    )],
                },
                SpellMode {
                    text: "Draw a card.",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::draw(1)],
                },
                SpellMode {
                    text: "This creature becomes a copy of another target creature you control.",
                    targets: one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
                    program: &[Instruction::CopyTargetForSourceIncarnation],
                },
            ],
            selection: ModeSelection::Once,
        }],
    }],
    ..CardRules::EMPTY
};

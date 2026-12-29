// Direct typed behavior from the paired Oracle and pinned XMage sources.
const PLAYER: TargetSpec = TargetSpec::one(TargetRule::PLAYER);
const LAND: TargetSpec = TargetSpec::one(TargetRule::your_permanent(LAND_KIND));
const COUNTERS: Instruction = Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 3);
const SCRY: Instruction = Instruction::ArrangeLibrary {
    player: PlayerSet::Targeted,
    operation: LibraryArrangement::Scry,
    amount: AmountValue::Fixed(3),
};
const ANIMATE: Instruction = Instruction::AnimateEarthbendTargets;
const LAND_COUNTERS: Instruction =
    Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 3);
const REGISTER: Instruction = Instruction::RegisterEarthbendReturn;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal {
            modes: &[
                SpellMode {
                    text: "Choose no modes",
                    targets: TargetPlan::NONE,
                    program: &[],
                },
                SpellMode {
                    text: "Put three +1/+1 counters on Bumi",
                    targets: TargetPlan::NONE,
                    program: &[COUNTERS],
                },
                SpellMode {
                    text: "Target player scries 3",
                    targets: TargetPlan::Single(PLAYER),
                    program: &[SCRY],
                },
                SpellMode {
                    text: "Earthbend 3",
                    targets: TargetPlan::Single(LAND),
                    program: &[ANIMATE, LAND_COUNTERS, REGISTER],
                },
                SpellMode {
                    text: "Put counters on Bumi and scry",
                    targets: TargetPlan::Single(PLAYER),
                    program: &[COUNTERS, SCRY],
                },
                SpellMode {
                    text: "Put counters on Bumi and earthbend",
                    targets: TargetPlan::Single(LAND),
                    program: &[COUNTERS, ANIMATE, LAND_COUNTERS, REGISTER],
                },
                SpellMode {
                    text: "Scry and earthbend",
                    targets: TargetPlan::Groups(&[PLAYER, LAND]),
                    program: &[
                        SCRY,
                        Instruction::SelectGroup(1),
                        ANIMATE,
                        LAND_COUNTERS,
                        REGISTER,
                    ],
                },
                SpellMode {
                    text: "Put counters on Bumi, scry, and earthbend",
                    targets: TargetPlan::Groups(&[PLAYER, LAND]),
                    program: &[
                        COUNTERS,
                        SCRY,
                        Instruction::SelectGroup(1),
                        ANIMATE,
                        LAND_COUNTERS,
                        REGISTER,
                    ],
                },
            ],
            selection: ModeSelection::UpToStat {
                counts: &[0, 1, 1, 1, 2, 2, 2, 3],
                maximum: StatValue::Count(CountFilter {
                    subtype: Some("Lesson"),
                    ..CountFilter::in_your_graveyard(0)
                }),
            },
        }],
    }],
    ..CardRules::EMPTY
};

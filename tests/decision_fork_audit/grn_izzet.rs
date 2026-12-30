use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    cast_creature_type(audit);
    fixed_destination_copy(audit);
    ordered_copy_cohort(audit);
}

fn cast_creature_type(audit: &mut Audit) {
    const BOUNCE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec {
                rule: TargetRule::Filtered {
                    base: &TargetRule::CREATURE,
                    predicate: &TargetPredicate::CastChosenCreatureType,
                },
                min: 0,
                max: usize::MAX,
            }),
            &[Instruction::TargetsExactlyX, Instruction::RETURN_TO_HAND],
        ),
        extras: &CardExtras {
            x_symbols: 1,
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Grizzly Bears", "Divination"])
        .rules("Divination", &BOUNCE)
        .start(audit);
    t.resolve("Grizzly Bears");
    let bear = t.id("Grizzly Bears");
    t.announce("Divination");
    t.act(Action::ChooseX { value: 1 });
    assert_eq!(t.kind(), K::CastCreatureTypeChoice);
    t.act(Action::ChooseCreatureType {
        creature_type: CreatureType::from_name("Bear").unwrap(),
    });
    t.target_card("Grizzly Bears");
    t.pay();
    t.pass();
    assert_eq!(t.game().object_view(bear).zone, Zone::Hand);
}

fn fixed_destination_copy(audit: &mut Audit) {
    const OBSERVER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::OnlyTargeted {
                    filter: &CastFilter::InstantSorcery,
                    target: CastTarget::Source,
                },
                ordinal: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::CopyCastSpellToOtherCreature],
        }],
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Grizzly Bears", "Hill Giant", "Giant Growth"])
        .rules("Grizzly Bears", &OBSERVER)
        .start(audit);
    t.resolve("Grizzly Bears");
    t.resolve("Hill Giant");
    let giant = t.id("Hill Giant");
    let life = t.game().object_ref(giant);
    t.cast("Giant Growth", Some(t.target("Grizzly Bears")));
    t.pass();
    assert_eq!(t.kind(), K::EffectChoice);
    t.act(Action::ChooseEffectObject { object: life });
    t.pass();
    assert_eq!(t.game().object_view(giant).power, 6);
}

fn ordered_copy_cohort(audit: &mut Audit) {
    const OBSERVER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::Any,
                filter: CastFilter::OnlyTargeted {
                    filter: &CastFilter::InstantSorcery,
                    target: CastTarget::Source,
                },
                ordinal: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::CopyCastSpellToEachOtherCreature],
        }],
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Grizzly Bears", "Hill Giant", "Bear Cub", "Giant Growth"])
        .rules("Grizzly Bears", &OBSERVER)
        .start(audit);
    for name in ["Grizzly Bears", "Hill Giant", "Bear Cub"] {
        t.resolve(name);
    }
    let giant = t.id("Hill Giant");
    let cub = t.id("Bear Cub");
    let first = t.game().object_ref(cub);
    let second = t.game().object_ref(giant);
    t.cast("Giant Growth", Some(t.target("Grizzly Bears")));
    t.pass();
    assert_eq!(t.kind(), K::EffectChoice);
    t.act(Action::ChooseEffectObject { object: first });
    assert_eq!(t.kind(), K::EffectChoice);
    t.act(Action::ChooseEffectObject { object: second });

    t.pass();
    assert_eq!(t.game().object_view(giant).power, 6);
    assert_eq!(t.game().object_view(cub).power, 2);
    t.pass();
    assert_eq!(t.game().object_view(cub).power, 5);
}

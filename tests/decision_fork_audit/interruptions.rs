use super::*;
use Instruction::*;

pub(super) fn exercise(audit: &mut Audit) {
    resolving_spell_exile_choice(audit);
    opponent_discard_library_order(audit);
    damage_life_floor_replacement(audit);
    {
        // Returning from night to day during resolution requires a new
        // attachment, independent of the Aura's original target.
        const CYCLE: CardRules = spell(&[
            BecomeDayNight(DayNight::Night),
            BecomeDayNight(DayNight::Day),
        ]);
        let name = "Curse of Leeches // Leeching Lurker";
        let mut t = Deal::new(&[name, "Opt"]).rules("Opt", &CYCLE).start(audit);
        let curse = t.id(name);
        t.cast(name, Some(Target::Player(P1)));
        t.pass();
        assert_eq!(t.game().object_view(curse).attached_to_player, Some(P1));
        t.resolve("Opt");
        assert_eq!(t.kind(), K::AsTransform);
        t.act(Action::ChooseAuraPlayerAttachment { player: P0 });
        assert_eq!(t.game().object_view(curse).attached_to_player, Some(P0));
    }
    {
        const NIGHT: CardRules = spell(&[BecomeDayNight(DayNight::Night)]);
        const DAY: CardRules = spell(&[BecomeDayNight(DayNight::Day)]);
        const EQUIPMENT: CardRules = CardRules {
            effect: Effect::Permanent,
            activated: &[ActivatedAbility::equip(ManaCost::with_symbols(1, &[]))],
            triggers: &[TriggeredAbility::untargeted(
                TriggerCondition::EquippedCreatureTransforms,
                &[Instruction::gain_life(1)],
            )],
            ..CardRules::EMPTY
        };
        let curse = "Curse of Leeches // Leeching Lurker";
        let equipment = "Short Sword";
        let mut t = Deal::new(&[curse, equipment, "Opt", "Unsummon"])
            .rules("Opt", &NIGHT)
            .rules("Unsummon", &DAY)
            .rules(equipment, &EQUIPMENT)
            .start(audit);
        let bearer = t.id(curse);
        t.cast(curse, Some(Target::Player(P1)));
        t.pass();
        t.resolve("Opt");
        t.resolve(equipment);
        t.announce_ability(equipment, 0);
        t.act(Action::ChooseTarget {
            target: Target::Card(bearer),
        });
        if t.game().legal_actions().contains(&Action::FinishTargets) {
            t.act(Action::FinishTargets);
        }
        t.finish_payment();
        t.pass();
        let equipped = t.id(equipment);
        assert_eq!(
            t.game().object_view(equipped).attached_to,
            Some(t.game().object_ref(bearer))
        );
        let before = t.game().state.players[P0.index()].life;
        t.resolve("Unsummon");
        assert_eq!(t.kind(), K::AsTransform);
        t.act(Action::ChooseAuraPlayerAttachment { player: P1 });
        assert_eq!(t.game().object_view(equipped).attached_to, None);
        t.pass();
        assert_eq!(t.game().state.players[P0.index()].life, before + 1);
    }
    {
        const MILL: CardRules = spell(&[Instruction::mill(PlayerSet::Controller, 2)]);
        let name = "Ludevic, Necrogenius // Olag, Ludevic's Hubris";
        let mut t = Deal::new(&["Opt", name])
            .top(&["Grizzly Bears", "Bear Cub", "Forest"])
            .rules("Opt", &MILL)
            .start(audit);
        t.resolve("Opt");
        t.resolve(name);
        t.pass();
        t.announce_ability(name, 0);
        t.act(Action::ChooseX { value: 2 });
        t.finish_payment();
        t.pass();
        t.first(K::AsTransform);
    }
    const GAIN: CardRules = spell(&[const { Instruction::gain_life(1) }]);
    const LOSS: CardRules = spell(&[Instruction::lose_life(21)]);
    for (angel, other, spell, decision) in [
        (
            "Enduring Angel",
            "Enduring Angel",
            &LOSS,
            K::LifeLossReplacement,
        ),
        (
            "Angel of Vitality",
            "The Wind Crystal",
            &GAIN,
            K::LifeGainReplacement,
        ),
    ] {
        let mut t = Deal::new(&[angel, other, "Opt"])
            .rules("Opt", spell)
            .start(audit);
        t.resolve(other);
        t.resolve(angel);
        t.resolve("Opt");
        t.first(decision);
    }
    {
        let mut t = Deal::new(&["Undercity Sewers"])
            .top(&["Progenitus"])
            .other(&["Leyline of the Void"])
            .start(audit);
        t.land("Undercity Sewers");
        t.pass();
        t.pick(|a| {
            matches!(
                a,
                Action::ArrangeLibrary {
                    destination: LibraryDestination::Graveyard,
                    ..
                }
            )
        });
        t.first(K::ZoneReplacement);
    }
}

fn resolving_spell_exile_choice(audit: &mut Audit) {
    const SOURCE: CardRules = CardRules {
        triggers: &[
            TriggeredAbility {
                condition: TriggerCondition::SpellCast {
                    relation: CastRelation::You,
                    filter: CastFilter::Targeted {
                        filter: &CastFilter::InstantSorcery,
                        target: CastTarget::Creature(CastRelation::You),
                    },
                    ordinal: None,
                },
                targets: TargetPlan::NONE,
                program: &[ExileResolvingCastThenReturnAtEndStep { ability: 1 }],
            },
            TriggeredAbility {
                condition: TriggerCondition::Reflexive,
                targets: TargetPlan::NONE,
                program: &[ReturnDelayedExiledObjectsToHand],
            },
        ],
        ..opener(3, 4)
    };
    const REBOUND: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            &[Instruction::gain_life(1)],
        ),
        keywords: Keywords::REBOUND,
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Hill Giant", "Giant Growth"])
        .rules("Hill Giant", &SOURCE)
        .rules("Giant Growth", &REBOUND)
        .start(audit);
    let spell = t.id("Giant Growth");
    t.cast("Giant Growth", Some(t.target("Hill Giant")));
    t.pass();
    t.pass();
    assert_eq!(t.kind(), K::ZoneReplacement);
    t.pick(|action| {
        matches!(
            action,
            Action::ChooseZoneReplacement {
                effect: ZoneReplacementKind::ExileOnResolutionReturn { .. }
            }
        )
    });
    for _ in 0..24 {
        if t.game().state.step == Step::End {
            break;
        }
        match t.kind() {
            K::Priority => t.act(Action::Pass),
            K::Attackers => t.act(Action::FinishAttackers),
            K::Blockers => t.act(Action::FinishBlockers),
            other => panic!("unexpected decision before the end step: {other:?}"),
        }
    }
    assert_eq!(t.game().state.step, Step::End);
    t.pass();
    assert_eq!(t.game().object_view(spell).zone, Zone::Hand);
}

fn damage_life_floor_replacement(audit: &mut Audit) {
    const ALTERNATE: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::TransformOnLethalLifeLoss { life: 3 }],
        }],
        ..opener(2, 2)
    };
    const PROTECT: CardRules = spell(&[DamageLifeFloorThisTurn]);
    const DAMAGE: CardRules = spell(&[Instruction::damage_players(PlayerSet::Controller, 22)]);
    let mut t = Deal::new(&["Grizzly Bears", "Opt", "Consider"])
        .rules("Grizzly Bears", &ALTERNATE)
        .rules("Opt", &PROTECT)
        .rules("Consider", &DAMAGE)
        .start(audit);
    assert_eq!(
        t.game().object_view(t.id("Grizzly Bears")).zone,
        Zone::Battlefield
    );
    t.resolve("Opt");
    t.resolve("Consider");
    assert_eq!(t.kind(), K::LifeLossReplacement);
    let source = t.game().observe(P0).damage_life_floors[0].source;
    t.pick(|action| matches!(action, Action::ChooseReplacement { source: exact, .. } if *exact == source));
    assert_eq!(t.game().state.players[P0.index()].life, 1);
}

fn opponent_discard_library_order(audit: &mut Audit) {
    const ACADEMY: CardRules = CardRules {
        effect: Effect::Land,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::OpponentCausedDiscardMayRevealToLibraryTop],
        }],
        extras: &CardExtras {
            opening_hand_battlefield: true,
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    const DISCARD: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
            &[Instruction::discard_from(
                PlayerSet::Targeted,
                AmountValue::Fixed(2),
            )],
        ),
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Opt"])
        .other(&["Detection Tower", "Mind Stone", "Solemn Simulacrum"])
        .rules("Detection Tower", &ACADEMY)
        .rules("Opt", &DISCARD)
        .start(audit);
    let first = t.id("Mind Stone");
    let second = t.id("Solemn Simulacrum");
    t.cast("Opt", Some(Target::Player(P1)));
    t.pass();
    for card in [first, second] {
        t.act(Action::Discard { card });
    }
    for _ in 0..2 {
        assert_eq!(t.kind(), K::ZoneReplacement);
        assert!(t.game().observe(P0).zone_replacement_choice.is_none());
        t.act(Action::ChooseZoneReplacement {
            effect: ZoneReplacementKind::RevealDiscardToLibraryTop,
        });
    }
    assert_eq!(t.kind(), K::ZoneReplacement);
    assert_eq!(t.game().actor(), Some(P1));
    let object = t.game().object_ref(first);
    t.act(Action::OrderDiscardedLibraryTop { object });
    assert_eq!(t.game().top_library_card(P1), Some(first));
    assert_eq!(t.game().observe(P0).zone_reveals.len(), 2);
}

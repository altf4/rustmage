use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::engine::temporary_copy::CopyDeadline;
use rustmage_core::{cards::*, engine::*};

const SPIRIT: CopyExceptions = CopyExceptions {
    add_spirit_subtype: true,
    ..CopyExceptions::NONE
};
const LEAVES: TriggerCondition = TriggerCondition::SelfLeaves;
const BONUS: StaticModifier = StaticModifier {
    own_turn: false,
    requires_life_gain: false,
    filter: CreatureFilter {
        relation: 0,
        other: false,
        subtype: Some("Spirit"),
        keyword: Keywords::NONE,
        attacking: false,
        tokens: None,
        artifact: false,
    },
    stats: Stats {
        power: 1,
        toughness: 1,
    },
};
const KEYWORDS: Keywords = Keywords::HASTE.union(Keywords::TRAMPLE);
const SOURCE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::ControlledSubtypeKeywords {
                subtype: "Spirit",
                keywords: KEYWORDS,
            }],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::StaticModifier(0, BONUS)],
        },
    ],
    extras: &CardExtras {
        static_modifiers: &[BONUS],
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::CreatureDies {
                relation: CastRelation::You,
                other: true,
                nontoken: true,
                subtype: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileDeathAndCopyWithLinkedTrigger {
                exceptions: &SPIRIT,
                ability: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::CopiedTemplate(&LEAVES),
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnLinkedExileToGraveyard],
        },
    ],
    ..CardRules::EMPTY
};
const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::CreateCopyToken {
            subject: Subject::Targets,
            amount: 1,
        }],
    ),
    ..CardRules::EMPTY
};
const LOCK: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::GraveyardCardsCannotBeExiled],
    }],
    ..CardRules::EMPTY
};
const REPLACE: ReplacementSpec = ReplacementSpec::ReplaceTokens(Card::DrakeToken);
const SUBSTITUTE: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, REPLACE)],
    }],
    extras: &CardExtras {
        replacement_effects: &[REPLACE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}
fn tokens(g: &Game, p: Player) -> Vec<ObjectView> {
    g.observe(p)
        .objects
        .into_iter()
        .filter(|o| o.zone == Zone::Battlefield && o.is_token())
        .collect()
}
fn resolve_top(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn drain(g: &mut Game) {
    for _ in 0..80 {
        if matches!(g.state.pending, Pending::Priority)
            && g.state.stack.is_empty()
            && g.state.resolving.is_none()
        {
            return;
        }
        choose(g, |a| {
            matches!(
                a,
                Action::Pass | Action::PutTrigger { .. } | Action::ChooseEntryTimestamp { .. }
            )
        });
    }
    panic!("unresolved entry or trigger");
}
fn bounce_to_trigger(g: &mut Game, p: Player, id: CardId) {
    let spell = put(g, p, "Unsummon", Zone::Hand);
    cast(g, spell, Some(Target::Card(id)));
    resolve_top(g);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.state.stack.last().unwrap().source.unwrap().id, id);
}

#[test]
fn stolen_death_uses_battlefield_copy_values_and_only_the_actual_doubled_copies_return_the_exiled_owner_card()
 {
    let p = Player::P0;
    let q = p.other();
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &SOURCE),
        (named("Opt"), &COPY),
        (named("Short Bow"), &LOCK),
        (named("Prophetic Prism"), &SUBSTITUTE),
    ]);
    let mut g = scenario(p);
    spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    let material = put(&mut g, q, "Llanowar Elves", Zone::Battlefield);
    let blueprint = put(&mut g, q, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, "True Polymorph", Zone::Hand);
    announce(
        &mut g,
        spell,
        &[Target::Card(material), Target::Card(blueprint)],
    );
    settle(&mut g);
    g.change_controller(g.object_ref(material), p);
    g.add_counter(material, CounterKind::PlusOne, 2);
    assert_eq!(g.object_view(material).power, 5);
    let spell = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(material)));
    resolve_top(&mut g);
    assert_eq!(g.object_view(material).zone, Zone::Graveyard);
    assert_eq!(g.object_view(material).card, named("Llanowar Elves"));
    assert_eq!(g.state.stack.len(), 1);
    assert!(g.state.stack.last().unwrap().targets.is_empty());
    let mut moved = g.clone();
    moved.move_object(material, Zone::Exile);
    moved.move_object(material, Zone::Graveyard);
    drain(&mut moved);
    assert!(tokens(&moved, p).is_empty());
    assert_eq!(moved.object_view(material).zone, Zone::Graveyard);
    let mut blocked = g.clone();
    put(&mut blocked, q, "Short Bow", Zone::Battlefield);
    drain(&mut blocked);
    assert!(tokens(&blocked, p).is_empty());
    assert_eq!(blocked.object_view(material).zone, Zone::Graveyard);
    let mut substituted = g.clone();
    put(&mut substituted, p, "Prophetic Prism", Zone::Battlefield);
    drain(&mut substituted);
    let alternative = tokens(&substituted, p);
    assert_eq!(alternative.len(), 1);
    assert_eq!(alternative[0].card, Card::DrakeToken);
    assert!(substituted.observe(p).linked_exile.is_empty());
    assert_eq!(substituted.object_view(material).zone, Zone::Exile);
    put(&mut g, p, "Doubling Season", Zone::Battlefield);
    drain(&mut g);
    let spirits = tokens(&g, p);
    assert_eq!(spirits.len(), 2);
    for spirit in &spirits {
        assert_eq!(
            (spirit.card, spirit.power, spirit.toughness),
            (named("Hill Giant"), 4, 4)
        );
        assert!(g.has_subtype(spirit.id, "Spirit") && g.has_subtype(spirit.id, "Giant"));
        assert_eq!((spirit.owner, spirit.controller), (p, p));
        assert!(spirit.keywords.contains(KEYWORDS));
        assert_eq!(spirit.counters.plus_one, 0);
    }
    let exiled = g.object_ref(material);
    assert_eq!(g.object_view(material).zone, Zone::Exile);
    let copied = put(&mut g, p, "Opt", Zone::Hand);
    cast(&mut g, copied, Some(Target::Card(spirits[0].id)));
    drain(&mut g);
    let independent = tokens(&g, p)
        .into_iter()
        .filter(|o| !spirits.iter().any(|s| s.id == o.id))
        .collect::<Vec<_>>();
    assert_eq!(independent.len(), 2);
    assert_eq!(independent[0].copied_triggers, spirits[0].copied_triggers);
    bounce_to_trigger(&mut g, p, independent[0].id);
    drain(&mut g);
    assert_eq!(g.object_ref(material), exiled);
    for spirit in &spirits {
        let mut departing = g.clone();
        bounce_to_trigger(&mut departing, p, spirit.id);
        let saved = departing.snapshot();
        let mut stale = departing.clone();
        stale.move_object(material, Zone::Hand);
        stale.move_object(material, Zone::Exile);
        drain(&mut stale);
        assert_eq!(stale.object_view(material).zone, Zone::Exile);
        drain(&mut departing);
        assert_eq!(
            (
                departing.object_view(material).zone,
                departing.object_view(material).owner
            ),
            (Zone::Graveyard, q)
        );
        stale.restore(&saved).unwrap();
        drain(&mut stale);
        assert_eq!(departing.snapshot(), stale.snapshot());
    }
}

#[test]
fn simultaneous_deaths_create_independent_exile_links_after_the_provider_leaves() {
    let p = Player::P1;
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SOURCE)]);
    let mut g = scenario(p);
    let source = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    let artifact = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let recipe = CopyRecipe::new(named("Short Bow")).with_exceptions(CopyExceptions {
        add_card_types: 128,
        ..SPIRIT
    });
    g.apply_temporary_copy(g.object_ref(artifact), recipe, CopyDeadline::EndOfTurn);
    assert!(g.current_kinds(artifact) & 1 == 0 && g.has_subtype(artifact, "Spirit"));
    assert!(g.keywords(artifact).contains(KEYWORDS));
    let first = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let second = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let wrath = put(&mut g, p, "Day of Judgment", Zone::Hand);
    cast(&mut g, wrath, None);
    drain(&mut g);
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
    assert_eq!(g.object_view(enemy).zone, Zone::Graveyard);
    assert!(!g.keywords(artifact).contains(KEYWORDS));
    let spirits = tokens(&g, p);
    assert_eq!(spirits.len(), 2);
    assert!(
        spirits
            .iter()
            .all(|s| s.power == 3 && !s.keywords.contains(KEYWORDS))
    );
    for spirit in &spirits {
        let expected = g
            .observe(p)
            .linked_exile
            .into_iter()
            .filter(|link| link.source == spirit.reference)
            .map(|row| row.exiled.card)
            .collect::<Vec<_>>();
        assert_eq!(expected.len(), 1);
        let id = expected[0];
        let other = if id == first {
            second
        } else {
            assert_eq!(id, second);
            first
        };
        let mut branch = g.clone();
        bounce_to_trigger(&mut branch, p, spirit.id);
        drain(&mut branch);
        assert_eq!(branch.object_view(id).zone, Zone::Graveyard);
        assert_eq!(branch.object_view(other).zone, Zone::Exile);
    }
}

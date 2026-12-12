//! Printed Crimson Vow reprints retain their existing identities and rules.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn mana(color: usize) -> Mana {
    let mut result = [0; 6];
    result[color] = 1;
    result
}
fn modal(g: &mut Game, spell: CardId, mode: u16, target: CardId) {
    act(g, Action::AnnounceCast { card: spell });
    act(g, Action::ChooseMode { mode });
    act(
        g,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
    pay(g);
}

#[test]
fn the_five_basics_and_five_duals_supply_only_their_printed_colors() {
    for (name, colors) in [
        ("Plains", &[0][..]),
        ("Island", &[1][..]),
        ("Swamp", &[2][..]),
        ("Mountain", &[3][..]),
        ("Forest", &[4][..]),
        ("Deathcap Glade", &[2, 4][..]),
        ("Dreamroot Cascade", &[1, 4][..]),
        ("Shattered Sanctum", &[0, 2][..]),
        ("Stormcarved Coast", &[1, 3][..]),
        ("Sundown Pass", &[0, 3][..]),
    ] {
        let p = Player::P1;
        for others in 0..=2 {
            let mut g = scenario(p);
            for _ in 0..others {
                put(&mut g, p, "Forest", Zone::Battlefield);
            }
            put(&mut g, p.other(), "Forest", Zone::Battlefield);
            let land = put(&mut g, p, name, Zone::Hand);
            g.state.players[p.index()].mana = [0; 6];
            act(&mut g, Action::PlayLand { card: land });
            let tapped = g.object_view(land).tapped;
            assert_eq!(
                tapped,
                colors.len() == 2 && others < 2,
                "{name} with {others} other lands"
            );
            if tapped {
                continue;
            }
            if colors.len() == 1 {
                act(&mut g, Action::TapMana { card: land });
                assert_eq!(g.state.players[p.index()].mana, mana(colors[0]));
                continue;
            }
            for color in 0..6 {
                let mut child = g.clone();
                let action = Action::ActivateMana {
                    card: land,
                    ability: 0,
                    payment: [0; 6],
                    counter_payment: Counters::default(),
                    production: mana(color),
                };
                if colors.contains(&color) {
                    act(&mut child, action);
                    assert!(child.object_view(land).tapped);
                    assert_eq!(child.state.players[p.index()].mana, mana(color));
                } else {
                    reject(&mut child, action);
                }
            }
        }
    }
}

#[test]
fn evolving_wilds_sacrifices_before_its_private_basic_land_search() {
    let p = Player::P0;
    let mut g = scenario(p);
    let land = put(&mut g, p, "Evolving Wilds", Zone::Battlefield);
    let target = put(&mut g, p, "Swamp", Zone::Library);
    let invalid = put(&mut g, p, "Deathcap Glade", Zone::Library);
    act(
        &mut g,
        Action::Activate {
            card: land,
            ability: 0,
            target: None,
            payment: [0; 6],
            counter_payment: Counters::default(),
        },
    );
    assert_eq!(g.object_view(land).zone, Zone::Graveyard);
    pass_pair(&mut g);
    assert!(g.observe(p.other()).search_choice.is_none());
    reject(&mut g, Action::ChooseSearch { card: invalid });
    let mut skip = g.clone();
    act(&mut skip, Action::FinishSearch);
    assert_eq!(skip.object_view(target).zone, Zone::Library);
    act(&mut g, Action::ChooseSearch { card: target });
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    settle(&mut g);
    assert!(g.on_battlefield(target) && g.object_view(target).tapped);
}

#[test]
fn combat_spells_apply_the_printed_stat_changes_keywords_and_graveyard_count() {
    let p = Player::P0;
    for (name, power, toughness, keyword) in [
        ("Adamant Will", 4, 4, Keywords::INDESTRUCTIBLE),
        ("Sure Strike", 5, 2, Keywords::FIRST_STRIKE),
        ("Ancestral Anger", 5, 2, Keywords::TRAMPLE),
    ] {
        let mut g = scenario(p);
        let c = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        let spell = put(&mut g, p, name, Zone::Hand);
        for _ in 0..2 {
            put(&mut g, p, "Ancestral Anger", Zone::Graveyard);
        }
        put(&mut g, p.other(), "Ancestral Anger", Zone::Graveyard);
        cast(&mut g, spell, Some(Target::Card(c)));
        settle(&mut g);
        let o = g.object_view(c);
        assert_eq!((o.power, o.toughness), (power, toughness), "{name}");
        assert!(o.keywords.contains(keyword));
        assert_eq!(
            g.state.players[p.index()].cards_drawn_this_turn,
            u64::from(name == "Ancestral Anger")
        );
    }
}

#[test]
fn undying_malice_returns_only_the_exact_creature_tapped_to_its_owner() {
    let p = Player::P0;
    let mut g = scenario(p);
    let c = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let old = g.object_ref(c);
    g.change_controller(old, p);
    let protection = put(&mut g, p, "Undying Malice", Zone::Hand);
    let doom = put(&mut g, p, "Hero's Downfall", Zone::Hand);
    cast(&mut g, protection, Some(Target::Card(c)));
    settle(&mut g);
    cast(&mut g, doom, Some(Target::Card(c)));
    pass_pair(&mut g);
    assert_eq!(g.object_view(c).zone, Zone::Graveyard);
    let mut gone = g.clone();
    gone.move_object(c, Zone::Exile);
    settle(&mut gone);
    assert_eq!(gone.object_view(c).zone, Zone::Exile);
    settle(&mut g);
    assert_ne!(g.object_ref(c), old);
    let o = g.object_view(c);
    assert_eq!(o.controller, p.other());
    assert!(o.tapped);
    assert_eq!(o.counters.get(CounterKind::PlusOne), 1);
}

#[test]
fn halana_and_alena_use_current_power_and_another_controlled_creature() {
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Halana and Alena, Partners", Zone::Battlefield);
    let friend = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    assert!(
        g.object_view(source)
            .keywords
            .contains(Keywords::FIRST_STRIKE.union(Keywords::REACH))
    );
    g.begin_step(Step::BeginCombat);
    g.prepare_triggers();
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(source),
        },
    );
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(friend),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    g.add_counter(source, CounterKind::PlusOne, 2);
    settle(&mut g);
    assert_eq!(g.counter_count(friend, CounterKind::PlusOne), 4);
    assert!(g.object_view(friend).keywords.contains(Keywords::HASTE));
}

#[test]
fn syncopate_preserves_both_tax_payment_routes_and_exiles_only_a_countered_spell() {
    let p = Player::P0;
    let mut g = scenario(p);
    let target = put(&mut g, p, "Divination", Zone::Hand);
    let counter = put(&mut g, p.other(), "Syncopate", Zone::Hand);
    cast(&mut g, target, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::AnnounceCast { card: counter });
    act(&mut g, Action::ChooseX { value: 2 });
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Spell(target),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    pay(&mut g);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
    pass_pair(&mut g);
    let mut paid = g.clone();
    act(
        &mut paid,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 2],
        },
    );
    settle(&mut paid);
    assert_eq!(paid.state.players[p.index()].cards_drawn_this_turn, 2);
    act(&mut g, Action::DeclineResolutionMana);
    settle(&mut g);
    assert_eq!(g.object_view(target).zone, Zone::Exile);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 0);
}

#[test]
fn abrade_and_valorous_stance_exercise_both_modes_and_recheck_toughness() {
    let p = Player::P0;
    let mut base = scenario(p);
    let creature = put(&mut base, p.other(), "Hill Giant", Zone::Battlefield);
    let artifact = put(&mut base, p.other(), "Short Bow", Zone::Battlefield);
    let abrade = put(&mut base, p, "Abrade", Zone::Hand);
    let stance = put(&mut base, p, "Valorous Stance", Zone::Hand);
    for (mode, id) in [(0, creature), (1, artifact)] {
        let mut g = base.clone();
        modal(&mut g, abrade, mode, id);
        settle(&mut g);
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    let mut protected = base.clone();
    modal(&mut protected, stance, 0, creature);
    settle(&mut protected);
    modal(&mut protected, abrade, 0, creature);
    settle(&mut protected);
    assert!(protected.on_battlefield(creature));
    let mut g = base;
    g.add_counter(creature, CounterKind::PlusOne, 1);
    modal(&mut g, stance, 1, creature);
    let mut small = g.clone();
    small.set_counters(creature, Counters::default());
    settle(&mut small);
    assert!(small.on_battlefield(creature));
    settle(&mut g);
    assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
}

#[test]
fn reckless_impulse_exiles_two_exact_cards_for_its_controller_to_play() {
    let p = Player::P0;
    let mut g = scenario(p);
    let land = put(&mut g, p, "Island", Zone::Library);
    let creature = put(&mut g, p, "Grizzly Bears", Zone::Library);
    let spell = put(&mut g, p, "Reckless Impulse", Zone::Hand);
    cast(&mut g, spell, None);
    settle(&mut g);
    let permissions = g.observe(p).exile_permissions;
    for id in [land, creature] {
        assert!(permissions.iter().any(|r| r.object == g.object_ref(id)
            && r.player == p
            && r.expiry == ExilePlayExpiry::EndOfNextTurn));
    }
    act(&mut g, Action::PlayLand { card: land });
    act(&mut g, Action::AnnounceExile { card: creature });
    pay(&mut g);
    settle(&mut g);
    assert!(g.on_battlefield(land) && g.on_battlefield(creature));
}

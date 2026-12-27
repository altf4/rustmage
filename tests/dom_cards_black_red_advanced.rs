//! Played Dominaria walkers, legendary sorceries, and advanced payment routes.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn pick_target(g: &mut Game, target: Target) {
    act(g, Action::ChooseTarget { target });
}
fn finish(g: &mut Game) {
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}
fn activate(g: &mut Game, card: CardId, ability: u16, target: Option<Target>) {
    act(
        g,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if let Some(target) = target {
        pick_target(g, target);
        finish(g);
    }
}
fn walker(g: &mut Game, p: Player, name: &str, life: u64) -> CardId {
    let id = put(g, p, name, Zone::Battlefield);
    g.add_counter(id, CounterKind::Loyalty, life);
    id
}
fn declare(g: &mut Game, attackers: &[CardId]) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for &card in attackers {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
}

#[test]
fn chandras_outburst_hits_a_walker_and_finds_chandra_from_the_selected_zone() {
    let mut g = scenario(P);
    let foe = walker(&mut g, Q, "Nissa, Who Shakes the World", 6);
    let found = put(&mut g, P, "Chandra, Bold Pyromancer", Zone::Graveyard);
    let spell = put(&mut g, P, "Chandra's Outburst", Zone::Hand);
    let library = g.state.players[P.index()].library.clone();
    cast(&mut g, spell, Some(Target::Card(foe)));
    passes(&mut g);
    assert_eq!(g.counter_count(foe, CounterKind::Loyalty), 2);
    act(
        &mut g,
        Action::ChooseSearchZones {
            library: false,
            graveyard: true,
        },
    );
    act(&mut g, Action::ChooseSearch { card: found });
    act(&mut g, Action::FinishSearch);
    assert_eq!(g.object_view(found).zone, Zone::Hand);
    assert_eq!(g.state.players[P.index()].library, library);
}

#[test]
fn chandra_bold_pyromancer_uses_three_distinct_target_routes() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Chandra, Bold Pyromancer", Zone::Hand);
    cast(&mut g, card, None);
    settle(&mut g);
    assert_eq!(g.counter_count(card, CounterKind::Loyalty), 5);
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let enemy_walker = walker(&mut g, Q, "Nissa, Who Shakes the World", 12);
    for (ability, target) in [
        (0, Target::Player(Q)),
        (1, Target::Card(enemy_walker)),
        (2, Target::Player(Q)),
    ] {
        let mut branch = g.clone();
        if ability == 2 {
            branch.add_counter(card, CounterKind::Loyalty, 3);
        }
        let red = branch.state.players[P.index()].mana[3];
        activate(&mut branch, card, ability, Some(target));
        pay(&mut branch);
        settle(&mut branch);
        match ability {
            0 => {
                assert_eq!(branch.state.players[P.index()].mana[3], red + 2);
                assert_eq!(branch.state.players[Q.index()].life, 18);
            }
            1 => {
                assert_eq!(branch.counter_count(enemy_walker, CounterKind::Loyalty), 9);
                assert_eq!(branch.state.players[Q.index()].life, 20);
            }
            _ => {
                assert_eq!(branch.state.players[Q.index()].life, 10);
                assert_eq!(branch.counter_count(enemy_walker, CounterKind::Loyalty), 2);
                assert_eq!(branch.object_view(enemy).zone, Zone::Graveyard);
                assert_eq!(branch.object_view(ally).zone, Zone::Battlefield);
            }
        }
    }
}

#[test]
fn fight_with_fire_uses_its_declared_division_instead_of_normal_damage() {
    let mut g = scenario(P);
    let creature = put(&mut g, Q, "Colossal Dreadmaw", Zone::Battlefield);
    let spell = put(&mut g, P, "Fight with Fire", Zone::Hand);
    let mut normal = g.clone();
    act(&mut normal, Action::AnnounceCast { card: spell });
    act(&mut normal, Action::ChooseKicker { pay: false });
    pick_target(&mut normal, Target::Card(creature));
    finish(&mut normal);
    pay(&mut normal);
    settle(&mut normal);
    assert_eq!(normal.object_view(creature).damage, 5);
    act(&mut g, Action::AnnounceCast { card: spell });
    act(&mut g, Action::ChooseKicker { pay: true });
    pick_target(&mut g, Target::Player(Q));
    pick_target(&mut g, Target::Card(creature));
    finish(&mut g);
    act(&mut g, Action::AllocateTargetAmount { amount: 6 });
    act(&mut g, Action::AllocateTargetAmount { amount: 4 });
    pay(&mut g);
    g.move_object(creature, Zone::Exile);
    settle(&mut g);
    assert_eq!(g.state.players[Q.index()].life, 14);
}

#[test]
fn sacrifice_kickers_distinguish_the_paid_targets_and_the_replacement_debuff() {
    let mut g = scenario(P);
    let artifact = put(&mut g, P, "Swiftfoot Boots", Zone::Battlefield);
    let victim = put(&mut g, Q, "Colossal Dreadmaw", Zone::Battlefield);
    let spell = put(&mut g, P, "Goblin Barrage", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    act(&mut g, Action::ChooseKicker { pay: true });
    pick_target(&mut g, Target::Card(victim));
    pick_target(&mut g, Target::Player(Q));
    finish(&mut g);
    let object = g.object_ref(artifact);
    act(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(artifact).zone, Zone::Graveyard);
    assert_eq!(g.object_view(victim).damage, 4);
    assert_eq!(g.state.players[Q.index()].life, 16);
    let fodder = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let offering = put(&mut g, P, "Vicious Offering", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: offering });
    act(&mut g, Action::ChooseKicker { pay: true });
    pick_target(&mut g, Target::Card(victim));
    finish(&mut g);
    let object = g.object_ref(fodder);
    act(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(fodder).zone, Zone::Graveyard);
    assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
}

#[test]
fn jaya_ballard_restricts_her_mana_and_her_emblem_to_spells_of_the_printed_kinds() {
    let mut g = scenario(P);
    let jaya = walker(&mut g, P, "Jaya Ballard", 8);
    let creature = put(&mut g, P, "Pyromantic Pilgrim", Zone::Hand);
    let spell = put(&mut g, P, "Shock", Zone::Graveyard);
    let mut mana = g.clone();
    mana.state.players[P.index()].mana = [0; 6];
    activate(&mut mana, jaya, 0, None);
    pay(&mut mana);
    settle(&mut mana);
    assert_eq!(mana.state.players[P.index()].mana[3], 3);
    reject(&mut mana, Action::AnnounceCast { card: creature });
    let red_spell = put(&mut mana, P, "Shock", Zone::Hand);
    cast(&mut mana, red_spell, Some(Target::Player(Q)));
    settle(&mut mana);
    assert_eq!(mana.state.players[Q.index()].life, 18);
    let mut rummage = g.clone();
    activate(&mut rummage, jaya, 1, None);
    pay(&mut rummage);
    passes(&mut rummage);
    act(&mut rummage, Action::Discard { card: creature });
    if rummage
        .legal_actions()
        .contains(&Action::FinishEffectChoice)
    {
        act(&mut rummage, Action::FinishEffectChoice);
    }
    settle(&mut rummage);
    assert_eq!(rummage.state.players[P.index()].cards_drawn_this_turn, 1);
    activate(&mut g, jaya, 2, None);
    pay(&mut g);
    settle(&mut g);
    let permission = g.observe(P).paid_graveyard_cast_permissions[0];
    assert!(permission.emblem_own_graveyard_instant_sorcery);
    assert_eq!(
        g.object_view(permission.source.card).card,
        Card::from_catalogue_id(12124)
    );
    let object = g.object_ref(spell);
    act(
        &mut g,
        Action::AnnounceGraveyardPaid {
            object,
            permission: permission.id,
            face: CastFace::Normal,
            method: CastMethod::Normal,
            flash_surcharge: false,
        },
    );
    pick_target(&mut g, Target::Player(Q));
    finish(&mut g);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[Q.index()].life, 18);
    assert_eq!(g.object_view(spell).zone, Zone::Exile);
}

#[test]
fn legendary_sorceries_require_a_legendary_creature_or_walker_and_keep_their_distinct_effects() {
    let mut g = scenario(P);
    let inferno = put(&mut g, P, "Jaya's Immolating Inferno", Zone::Hand);
    let offering = put(&mut g, P, "Yawgmoth's Vile Offering", Zone::Hand);
    let returnee = put(&mut g, Q, "Bear Cub", Zone::Graveyard);
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    for card in [inferno, offering] {
        reject(&mut g, Action::AnnounceCast { card });
    }
    put(&mut g, P, "Yargle, Glutton of Urborg", Zone::Battlefield);
    let mut damage = g.clone();
    act(&mut damage, Action::AnnounceCast { card: inferno });
    act(&mut damage, Action::ChooseX { value: 2 });
    pick_target(&mut damage, Target::Card(enemy));
    pick_target(&mut damage, Target::Player(Q));
    finish(&mut damage);
    pay(&mut damage);
    settle(&mut damage);
    assert_eq!(damage.object_view(enemy).damage, 2);
    assert_eq!(damage.state.players[Q.index()].life, 18);
    act(&mut g, Action::AnnounceCast { card: offering });
    pick_target(&mut g, Target::Card(returnee));
    finish(&mut g);
    pick_target(&mut g, Target::Card(enemy));
    finish(&mut g);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(returnee).controller, P);
    assert_eq!(g.object_view(returnee).zone, Zone::Battlefield);
    assert_eq!(g.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(g.object_view(offering).zone, Zone::Exile);
}

#[test]
fn attacking_hound_and_warcaller_qualify_different_exact_objects() {
    let mut g = scenario(P);
    let hound = put(&mut g, P, "Karplusan Hound", Zone::Battlefield);
    let caller = put(&mut g, P, "Keldon Warcaller", Zone::Battlefield);
    walker(&mut g, P, "Chandra, Bold Pyromancer", 5);
    let saga = put(&mut g, P, "The Flame of Keld", Zone::Battlefield);
    g.add_counter(saga, CounterKind::Lore, 1);
    declare(&mut g, &[hound, caller]);
    for _ in 0..4 {
        let menu = g.legal_actions();
        if menu.contains(&Action::ChooseTarget {
            target: Target::Player(Q),
        }) {
            pick_target(&mut g, Target::Player(Q));
            finish(&mut g);
        } else if menu.contains(&Action::ChooseTarget {
            target: Target::Card(saga),
        }) {
            pick_target(&mut g, Target::Card(saga));
            finish(&mut g);
        } else {
            break;
        }
    }
    settle(&mut g);
    assert_eq!(g.state.players[Q.index()].life, 18);
    assert_eq!(g.counter_count(saga, CounterKind::Lore), 2);
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 2);
}

#[test]
fn kazarov_counts_each_enemy_creature_damaged_by_its_paid_ability() {
    let mut g = scenario(P);
    let kazarov = put(&mut g, P, "Kazarov, Sengir Pureblood", Zone::Battlefield);
    let own = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let foe = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    for (target, amount) in [(own, 0), (foe, 1)] {
        activate(&mut g, kazarov, 0, Some(Target::Card(target)));
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.counter_count(kazarov, CounterKind::PlusOne), amount);
    }
    assert_eq!(g.object_view(foe).zone, Zone::Graveyard);
}

#[test]
fn lingering_phantom_and_squee_use_their_distinct_zone_permissions() {
    let mut g = scenario(P);
    let phantom = put(&mut g, P, "Lingering Phantom", Zone::Graveyard);
    let artifact = put(&mut g, P, "Swiftfoot Boots", Zone::Hand);
    cast(&mut g, artifact, None);
    passes(&mut g);
    act(
        &mut g,
        Action::PayResolutionMana {
            payment: [0, 0, 1, 0, 0, 0],
        },
    );
    settle(&mut g);
    assert_eq!(g.object_view(phantom).zone, Zone::Hand);
    for origin in [Zone::Graveyard, Zone::Exile] {
        let mut branch = g.clone();
        let squee = put(&mut branch, P, "Squee, the Immortal", origin);
        choose(&mut branch, |a| match *a {
            Action::AnnounceExile { card, .. } | Action::AnnounceCast { card } => card == squee,
            Action::AnnounceGraveyardFace { object, .. }
            | Action::AnnounceGraveyardPaid { object, .. } => object.card == squee,
            _ => false,
        });
        pay(&mut branch);
        settle(&mut branch);
        assert_eq!(branch.object_view(squee).zone, Zone::Battlefield);
    }
}

#[test]
fn settle_the_score_exiles_a_creature_and_chooses_an_exact_controlled_walker() {
    let mut g = scenario(P);
    let creature = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let own_walker = walker(&mut g, P, "Jaya Ballard", 5);
    let foe_walker = walker(&mut g, Q, "Chandra, Bold Pyromancer", 5);
    let spell = put(&mut g, P, "Settle the Score", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(creature)));
    passes(&mut g);
    assert_eq!(g.object_view(creature).zone, Zone::Exile);
    if matches!(g.state.pending, Pending::EffectChoice { .. }) {
        let object = g.object_ref(foe_walker);
        reject(&mut g, Action::ChooseEffectObject { object });
        let object = g.object_ref(own_walker);
        act(&mut g, Action::ChooseEffectObject { object });
    }
    settle(&mut g);
    assert_eq!(g.counter_count(own_walker, CounterKind::Loyalty), 7);
    assert_eq!(g.counter_count(foe_walker, CounterKind::Loyalty), 5);
}

fn choose_clause(g: &mut Game, wanted: CastCostClause) {
    let costs = g.observe(P).cast_costs.unwrap();
    let clause = costs
        .clauses
        .iter()
        .position(|line| line.clause == wanted && !line.paid)
        .unwrap() as u16;
    act(g, Action::ChooseCastCost { clause });
}

#[test]
fn torgaar_trades_creatures_for_generic_mana_then_can_raise_an_opponents_life() {
    let mut g = scenario(P);
    g.state.players[P.index()].mana = [0, 0, 2, 0, 0, 0];
    g.state.players[Q.index()].life = 3;
    let food = [(); 3].map(|_| put(&mut g, P, "Bear Cub", Zone::Battlefield));
    let torgaar = put(&mut g, P, "Torgaar, Famine Incarnate", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: torgaar });
    act(&mut g, Action::ChooseX { value: 3 });
    act(&mut g, Action::BeginOrderedCosts);
    choose_clause(&mut g, CastCostClause::Additional);
    for card in food {
        let object = g.object_ref(card);
        act(&mut g, Action::ChooseAdditionalCost { object });
    }
    choose_clause(&mut g, CastCostClause::Mana);
    pay(&mut g);
    passes(&mut g);
    pick_target(&mut g, Target::Player(Q));
    finish(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[Q.index()].life, 10);
    assert_eq!(g.object_view(torgaar).zone, Zone::Battlefield);
    assert!(
        food.iter()
            .all(|&id| g.object_view(id).zone == Zone::Graveyard)
    );
}

#[test]
fn urgoros_resolves_random_discard_or_draw_and_phoenix_attacks_only_after_a_declaration() {
    for with_hand in [false, true] {
        let mut g = scenario(P);
        let urgoros = put(&mut g, P, "Urgoros, the Empty One", Zone::Battlefield);
        let held = with_hand.then(|| put(&mut g, Q, "Bear Cub", Zone::Hand));
        declare(&mut g, &[urgoros]);
        passes(&mut g);
        act(&mut g, Action::FinishBlockers);
        passes(&mut g);
        settle(&mut g);
        assert_eq!(g.state.players[Q.index()].life, 16);
        assert_eq!(
            g.state.players[P.index()].cards_drawn_this_turn,
            u64::from(!with_hand)
        );
        if let Some(card) = held {
            assert_eq!(g.object_view(card).zone, Zone::Graveyard);
        }
    }
    let mut g = scenario(P);
    let phoenix = put(&mut g, P, "Warcry Phoenix", Zone::Graveyard);
    let attackers = [(); 3].map(|_| put(&mut g, P, "Bear Cub", Zone::Battlefield));
    declare(&mut g, &attackers);
    passes(&mut g);
    act(
        &mut g,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 3, 0, 0],
        },
    );
    assert_eq!(g.object_view(phoenix).zone, Zone::Battlefield);
    assert!(g.object_view(phoenix).tapped);
    assert!(g.state.attackers.iter().any(|row| row.card == phoenix));
}

#[test]
fn whisper_locks_its_target_before_two_distinct_sacrifices_including_itself() {
    let mut g = scenario(P);
    let whisper = put(&mut g, P, "Whisper, Blood Liturgist", Zone::Battlefield);
    let sacrificed = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let returned = put(&mut g, P, "Hill Giant", Zone::Graveyard);
    activate(&mut g, whisper, 0, Some(Target::Card(returned)));
    for id in [whisper, sacrificed] {
        let object = g.object_ref(id);
        act(&mut g, Action::ChooseAdditionalCost { object });
    }
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(whisper).zone, Zone::Graveyard);
    assert_eq!(g.object_view(sacrificed).zone, Zone::Graveyard);
    assert_eq!(g.object_view(returned).zone, Zone::Battlefield);
}

#[test]
fn wizards_lightning_gets_only_the_generic_discount_for_a_controlled_wizard() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Wizard's Lightning", Zone::Hand);
    put(&mut g, Q, "Merfolk Trickster", Zone::Battlefield);
    g.state.players[P.index()].mana = [0, 0, 0, 1, 0, 0];
    reject(&mut g, Action::AnnounceCast { card: spell });
    put(&mut g, P, "Merfolk Trickster", Zone::Battlefield);
    cast(&mut g, spell, Some(Target::Player(Q)));
    settle(&mut g);
    assert_eq!(g.state.players[Q.index()].life, 17);
}

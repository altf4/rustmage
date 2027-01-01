//! Artifact grants and X announcements use the actual caster, spell and contributors.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

fn contribute(game: &mut Game, donor: CardId, contribution: ConvokeContribution) {
    let object = game.object_ref(donor);
    act(
        game,
        Action::ChooseConvoker {
            object,
            contribution,
        },
    );
}

#[test]
fn colored_x_counts_each_mana_creature_only_once_and_locks_the_chosen_value() {
    const COLORED: CardRules = CardRules {
        effect: Effect::Creature(5, 4),
        extras: &CardExtras {
            has_convoke: true,
            x_symbols: 1,
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let definition = Card::from_name("Steel Leaf Champion").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &COLORED)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = spawn(&mut game, p, definition, Zone::Hand);
    let elf = put(&mut game, p, "Llanowar Elves", Zone::Battlefield);
    let bears = [(); 2].map(|_| put(&mut game, p, "Bear Cub", Zone::Battlefield));
    let giants = [(); 2].map(|_| put(&mut game, p, "Hill Giant", Zone::Battlefield));
    game.state.players[p.index()].mana = [0; 6];
    act(&mut game, Action::AnnounceCast { card: spell });
    assert_eq!(
        game.x_choice().unwrap().intervals,
        vec![XInterval {
            minimum: 0,
            maximum: 2
        }]
    );
    reject(&mut game, Action::ChooseX { value: 3 });
    act(&mut game, Action::ChooseX { value: 2 });
    act(&mut game, Action::TapMana { card: elf });
    act(&mut game, Action::BeginConvoke);
    for donor in [elf, giants[0]] {
        let object = game.object_ref(donor);
        reject(
            &mut game,
            Action::ChooseConvoker {
                object,
                contribution: ConvokeContribution::Green,
            },
        );
    }
    for id in bears {
        contribute(&mut game, id, ConvokeContribution::Green);
    }
    for id in giants {
        contribute(&mut game, id, ConvokeContribution::Generic);
    }
    pay(&mut game);
    assert_eq!(game.state.stack.last().unwrap().x, Some(2));
    assert_eq!(game.state.stack.last().unwrap().mana_value(), 5);
    assert!(
        bears
            .into_iter()
            .chain(giants)
            .all(|id| game.object_view(id).tapped)
    );
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
}

const PROVIDER: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ConvokeArtifactSpells],
    }],
    ..CardRules::EMPTY
};

#[test]
fn redundant_grants_fund_an_artifact_creatures_x_with_distinct_sick_creatures() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &PROVIDER)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let engineers = [(); 2].map(|_| {
        let id = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
        game.state.objects[id as usize].summoning_sick = true;
        id
    });
    let serpent = put(&mut game, p, "Stonecoil Serpent", Zone::Hand);
    game.state.players[p.index()].mana = [0; 6];
    act(&mut game, Action::AnnounceCast { card: serpent });
    reject(&mut game, Action::ChooseX { value: 3 });
    act(&mut game, Action::ChooseX { value: 2 });
    act(&mut game, Action::BeginConvoke);
    let choose = Action::ChooseConvoker {
        object: game.object_ref(engineers[0]),
        contribution: ConvokeContribution::Generic,
    };
    let saved = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == choose)
        .unwrap();
    let mut raw = game.clone();
    let mut indexed = game.clone();
    drop(game);
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(&mut raw, choose.clone());
    reject(&mut raw, choose);
    for child in [&mut raw, &mut indexed] {
        contribute(child, engineers[1], ConvokeContribution::Generic);
        pay(child);
        assert_eq!(child.state.stack.last().unwrap().mana_value(), 2);
        settle(child);
        assert_eq!(stats(child, serpent), (2, 2));
        assert!(engineers.iter().all(|id| child.object_view(*id).tapped));
    }
    assert_eq!(raw.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    assert_eq!(saved, indexed.snapshot());
}

#[test]
fn artifact_grants_apply_to_noncreatures_cast_from_exile_and_require_a_live_provider() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &PROVIDER)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let ally = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let other = spawn(&mut game, p.other(), Card::GrizzlyBears, Zone::Battlefield);
    let spell = put(&mut game, p.other(), "Mind Stone", Zone::Exile);
    game.grant_exile_play_permission_with_expiry(
        p,
        game.object_ref(spell),
        None,
        ExilePlayExpiry::WhileExiled,
    )
    .unwrap();
    game.state.players[p.index()].mana = [0; 6];
    let cast = Action::AnnounceExile { card: spell };
    reject(&mut game, cast.clone());
    let engineer = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    let mut stripped = game.clone();
    stripped.remove_abilities_exact(
        &[stripped.object_ref(engineer)],
        stripped.object_ref(other),
        p.other(),
        AnimationDuration::EndOfTurn,
    );
    reject(&mut stripped, cast.clone());
    act(&mut game, cast);
    act(&mut game, Action::BeginConvoke);
    for id in [engineer, ally] {
        contribute(&mut game, id, ConvokeContribution::Generic);
    }
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(spell).owner, p.other());
    assert_eq!(game.object_view(spell).controller, p);
    assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
}

#[test]
fn a_nonartifact_spell_needs_the_casters_live_type_change_in_the_payment_world() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &PROVIDER)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let engineer = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    let ally = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut game, p, "Bear Cub", Zone::Hand);
    let shock = put(&mut game, p, "Shock", Zone::Hand);
    put(
        &mut game,
        p.other(),
        "Encroaching Mycosynth",
        Zone::Battlefield,
    );
    game.state.players[p.index()].mana = [0; 6];
    let cast = Action::AnnounceCast { card: spell };
    reject(&mut game, cast.clone());
    let provider = put(&mut game, p, "Encroaching Mycosynth", Zone::Battlefield);
    reject(&mut game, Action::AnnounceCast { card: shock });
    let mut removed = game.clone();
    removed.move_object(provider, Zone::Exile);
    reject(&mut removed, cast.clone());
    act(&mut game, cast);
    act(&mut game, Action::BeginConvoke);
    contribute(&mut game, engineer, ConvokeContribution::Green);
    contribute(&mut game, ally, ConvokeContribution::Generic);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
    assert_ne!(game.current_kinds(spell) & ARTIFACT_KIND, 0);
}

#[test]
fn repeated_spell_queries_share_live_and_potential_provider_checks_per_world() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &PROVIDER)]);
    let p = Player::P1;
    let spell = Card::from_name("Mind Stone").unwrap();
    for width in [40, 171] {
        let mut game = scenario(p);
        for _ in 0..width {
            spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
        }
        Game::limit_next_legality_check(20 * game.state.objects.len());
        game.check_work(|| {
            ability_evaluation::during_visit(&game, || {
                for _ in 0..width {
                    assert!(convoke::potential(&game, spell, false));
                    assert!(convoke::available(&game, p, spell, false));
                    assert!(!convoke::available(&game, p.other(), spell, false));
                }
            });
        })
        .expect("grant eligibility should not rescan providers per spell");
    }
}

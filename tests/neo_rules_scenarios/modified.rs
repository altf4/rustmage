//! Kodama and Hot Spring use the current creature controller and attachment types.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const GRANT: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::ModifiedCreaturesYouControl,
    condition: None,
    power: None,
    toughness: None,
    bonus_power: 0,
    bonus_toughness: 0,
    keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
    cannot_block_subtype: None,
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::LiveKeywords(0, GRANT)],
}];
const PROVIDER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: GROUPS,
    extras: &CardExtras {
        static_ability_groups: GROUPS,
        live_static_effects: &[GRANT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn attach(game: &mut Game, owner: Player, name: &str, recipient: CardId) {
    let attachment = put(game, owner, name, Zone::Battlefield);
    game.state.objects[attachment as usize].attached_to = Some(game.object_ref(recipient));
}

#[test]
fn modified_keywords_change_attack_legality_and_follow_current_attachments() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PROVIDER)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let provider = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let marked = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let equipped = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let enchanted = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let hostile_aura = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let opposing = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let land = put(&mut game, player, "Forest", Zone::Battlefield);
        for card in [marked, equipped, enchanted, hostile_aura] {
            game.state.objects[card as usize].summoning_sick = true;
        }
        for card in [marked, opposing, land] {
            game.add_counter(card, CounterKind::Charge, 1);
        }
        attach(&mut game, player.other(), "Quick-Draw Katana", equipped);
        attach(&mut game, player, "Pacifism", enchanted);
        attach(&mut game, player.other(), "Pacifism", hostile_aura);
        for card in [marked, equipped, enchanted] {
            assert!(game.keywords(card).contains(GRANT.keywords));
        }
        for card in [provider, hostile_aura, opposing, land] {
            assert!(!game.keywords(card).contains(Keywords::HASTE));
            assert!(!game.keywords(card).contains(Keywords::TRAMPLE));
        }

        let mut removed = game.clone();
        let bounce = put(&mut removed, player, "Unsummon", Zone::Hand);
        cast(&mut removed, bounce, Some(Target::Card(provider)));
        settle(&mut removed);
        assert!(!removed.keywords(marked).contains(Keywords::HASTE));
        for branch in [&mut game, &mut removed] {
            branch.begin_step(Step::BeginCombat);
            act(branch, Action::Pass);
            act(branch, Action::Pass);
        }
        reject(&mut removed, Action::Attack { card: marked });
        reject(&mut game, Action::Attack { card: hostile_aura });
        act(&mut game, Action::Attack { card: marked });
        act(&mut game, Action::Attack { card: equipped });
    }
}
